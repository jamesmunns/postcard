use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote, quote_spanned};
use syn::{
    Data, DeriveInput, Fields, GenericParam, Generics, Path, Token, parse_quote,
    punctuated::Punctuated, spanned::Spanned,
};

/// allow-list of `#[serde(...)]` attributes that don't change what serde
/// serializes (in postcard).
///
/// `default` and `alias` only matter when a field is missing or has another
/// name, which can't happen in postcard, as fields are always present and
/// unnamed on the wire.
const IGNORED_SERDE_ATTRS: &[&str] = &[
    "alias",
    "borrow",
    "bound",
    "crate",
    "default",
    "deny_unknown_fields",
    "expecting",
];

pub fn do_derive_schema(input: DeriveInput) -> syn::Result<TokenStream> {
    let span = input.span();
    let name = &input.ident;

    let mut generator = Generator::new(&input)?;

    // Add a bound `T: Schema` to every type parameter T unless overridden by `#[postcard(bound = "...")]`
    let generics = match generator.bound.take() {
        Some(bounds) => {
            let mut generics = input.generics;
            generics.make_where_clause().predicates.extend(bounds);
            generics
        }
        None => generator.add_trait_bounds(input.generics),
    };
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let rename = SerdeAttrs::parse(&input.attrs, Place::ContainerOrVariant)?.rename;
    let ty = generator.generate_type(
        &input.data,
        span,
        rename.unwrap_or_else(|| name.to_string()),
    )?;

    let postcard_schema = &generator.postcard_schema;
    let expanded = quote! {
        impl #impl_generics #postcard_schema::Schema for #name #ty_generics #where_clause {
            const SCHEMA: &'static #postcard_schema::schema::DataModelType = #ty;
        }
    };

    Ok(expanded)
}

struct Generator {
    postcard_schema: Path,
    bound: Option<Punctuated<syn::WherePredicate, Token![,]>>,
}

impl Generator {
    fn new(input: &DeriveInput) -> syn::Result<Self> {
        let mut generator = Self {
            postcard_schema: parse_quote!(::postcard_schema),
            bound: None,
        };
        for attr in &input.attrs {
            if attr.path().is_ident("postcard") {
                attr.parse_nested_meta(|meta| {
                    // #[postcard(crate = path::to::postcard)]
                    if meta.path.is_ident("crate") {
                        generator.postcard_schema = meta.value()?.parse()?;
                        return Ok(());
                    }

                    // #[postcard(bound = "T: Schema")]
                    if meta.path.is_ident("bound") {
                        let bound = meta.value()?.parse::<syn::LitStr>()?;
                        let bound = bound.parse_with(
                            Punctuated::<syn::WherePredicate, Token![,]>::parse_terminated,
                        )?;
                        if generator.bound.is_some() {
                            return Err(meta.error("duplicate #[postcard(bound = \"...\")]"));
                        }
                        generator.bound = Some(bound);
                        return Ok(());
                    }

                    Err(meta.error("unsupported #[postcard] attribute"))
                })?;
            }
        }
        Ok(generator)
    }

    fn generate_type(
        &self,
        data: &Data,
        span: Span,
        name: String,
    ) -> Result<TokenStream, syn::Error> {
        let postcard_schema = &self.postcard_schema;
        match data {
            Data::Struct(data) => {
                let data = self.generate_struct(&data.fields)?;
                Ok(quote! {
                    &#postcard_schema::schema::DataModelType::Struct{
                        name: #name,
                        data: #data,
                    }
                })
            }
            Data::Enum(data) => {
                let variants = data
                    .variants
                    .iter()
                    .map(|v| {
                        reject_postcard_attrs(&v.attrs)?;
                        let rename = SerdeAttrs::parse(&v.attrs, Place::ContainerOrVariant)?.rename;
                        let name = rename.unwrap_or_else(|| v.ident.to_string());
                        let data = self.generate_variants(&v.fields)?;
                        Ok(quote! { #postcard_schema::schema::Variant { name: #name, data: #data } })
                    })
                    .collect::<syn::Result<Vec<_>>>()?;

                Ok(quote! {
                    &#postcard_schema::schema::DataModelType::Enum {
                        name: #name,
                        variants: &[#(&#variants),*],
                    }
                })
            }
            Data::Union(_) => Err(syn::Error::new(
                span,
                "#[derive(Schema)] does not support unions",
            )),
        }
    }

    fn generate_struct(&self, fields: &Fields) -> syn::Result<TokenStream> {
        let postcard_schema = &self.postcard_schema;
        match fields {
            syn::Fields::Named(fields) => {
                let fields = fields
                    .named
                    .iter()
                    .map(|f| self.generate_field(f))
                    .collect::<syn::Result<Vec<_>>>()?;
                Ok(quote! { #postcard_schema::schema::Data::Struct(&[
                    #( #fields ),*
                ]) })
            }
            syn::Fields::Unnamed(fields) => {
                if fields.unnamed.len() == 1 {
                    let f = &fields.unnamed[0];
                    let inner = self.generate_field(f)?;

                    Ok(quote! { #postcard_schema::schema::Data::Newtype(#inner) })
                } else {
                    let fields = fields
                        .unnamed
                        .iter()
                        .map(|f| self.generate_field(f))
                        .collect::<syn::Result<Vec<_>>>()?;
                    Ok(quote! { #postcard_schema::schema::Data::Tuple(&[
                        #( #fields ),*
                    ]) })
                }
            }
            syn::Fields::Unit => Ok(quote! { #postcard_schema::schema::Data::Unit }),
        }
    }

    fn generate_variants(&self, fields: &Fields) -> syn::Result<TokenStream> {
        let postcard_schema = &self.postcard_schema;
        match fields {
            syn::Fields::Named(fields) => {
                let fields = fields
                    .named
                    .iter()
                    .map(|f| self.generate_field(f))
                    .collect::<syn::Result<Vec<_>>>()?;
                Ok(quote! { #postcard_schema::schema::Data::Struct(&[
                    #( #fields ),*
                ]) })
            }
            syn::Fields::Unnamed(fields) => {
                if fields.unnamed.len() == 1 {
                    let f = &fields.unnamed[0];
                    let inner = self.generate_field(f)?;

                    Ok(quote! { #postcard_schema::schema::Data::Newtype(#inner) })
                } else {
                    let fields = fields
                        .unnamed
                        .iter()
                        .map(|f| self.generate_field(f))
                        .collect::<syn::Result<Vec<_>>>()?;
                    Ok(quote! { #postcard_schema::schema::Data::Tuple(&[
                        #( #fields ),*
                    ]) })
                }
            }
            syn::Fields::Unit => Ok(quote! { #postcard_schema::schema::Data::Unit }),
        }
    }

    fn generate_field(&self, field: &syn::Field) -> syn::Result<TokenStream> {
        let postcard_schema = &self.postcard_schema;
        let ty = &field.ty;
        reject_postcard_attrs(&field.attrs)?;
        let attrs = SerdeAttrs::parse(&field.attrs, Place::Field)?;
        if let Some(with_span) = attrs.custom_with {
            return Err(syn::Error::new(
                with_span,
                "#[derive(Schema)] can't tell what this serializes as; implement `Schema` by hand",
            ));
        }
        let schema = if attrs.serde_bytes {
            quote_spanned!(field.span()=> <#ty as #postcard_schema::__private::SerdeBytes>::SCHEMA)
        } else {
            quote_spanned!(field.span()=> <#ty as #postcard_schema::Schema>::SCHEMA)
        };
        Ok(match &field.ident {
            None => schema,
            Some(name) => {
                let name = attrs.rename.unwrap_or_else(|| name.to_string());
                quote_spanned!(field.span()=> &#postcard_schema::schema::NamedField { name: #name, ty: #schema })
            }
        })
    }

    /// Add a bound `T: Schema` to every type parameter T.
    fn add_trait_bounds(&self, mut generics: Generics) -> Generics {
        let postcard_schema = &self.postcard_schema;
        for param in &mut generics.params {
            if let GenericParam::Type(ref mut type_param) = *param {
                type_param
                    .bounds
                    .push(parse_quote!(#postcard_schema::Schema));
            }
        }
        generics
    }
}

/// robo: Reject every `#[postcard(...)]` attribute. Variants and fields don't take any.
fn reject_postcard_attrs(attrs: &[syn::Attribute]) -> syn::Result<()> {
    for attr in attrs.iter().filter(|a| a.path().is_ident("postcard")) {
        attr.parse_nested_meta(|meta| Err(meta.error("unsupported #[postcard] attribute")))?;
    }
    Ok(())
}

/// Where a `#[serde(...)]` attribute is located.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    ContainerOrVariant,
    Field,
}

/// The parts of `#[serde(...)]` attributes that change a derived schema
#[derive(Default)]
struct SerdeAttrs {
    rename: Option<String>,
    /// The field has `#[serde(with = "serde_bytes")]`
    serde_bytes: bool,
    /// robo: The span of the field's `with`, `serialize_with` or
    /// `deserialize_with` value, unless it's `with = "serde_bytes"`
    custom_with: Option<Span>,
}

impl SerdeAttrs {
    fn parse(attrs: &[syn::Attribute], place: Place) -> syn::Result<Self> {
        let mut out = Self::default();
        for attr in attrs.iter().filter(|a| a.path().is_ident("serde")) {
            attr.parse_nested_meta(|meta| {
                // #[serde(rename = "name")]
                if meta.path.is_ident("rename") && meta.input.peek(Token![=]) {
                    out.rename = Some(meta.value()?.parse::<syn::LitStr>()?.value());
                    return Ok(());
                }
                // #[serde(with = "...")], #[serde(serialize_with = "...")] and
                // #[serde(deserialize_with = "...")] on a field
                let is_with = meta.path.is_ident("with");
                let is_any_with = is_with
                    || meta.path.is_ident("serialize_with")
                    || meta.path.is_ident("deserialize_with");
                if place == Place::Field && is_any_with && meta.input.peek(Token![=]) {
                    let path = meta.value()?.parse::<syn::LitStr>()?;
                    if is_with && path.value() == "serde_bytes" {
                        out.serde_bytes = true;
                    } else {
                        // robo: `generate_field` rejects this.
                        out.custom_with.get_or_insert(path.span());
                    }
                    return Ok(());
                }
                if IGNORED_SERDE_ATTRS
                    .iter()
                    .any(|name| meta.path.is_ident(name))
                {
                    return skip_meta(&meta);
                }
                let name = meta.path.to_token_stream();
                let args = if meta.input.peek(syn::token::Paren) {
                    "(...)"
                } else {
                    ""
                };
                Err(meta.error(format!(
                    "#[derive(Schema)] does not support #[serde({name}{args})]; \
                     implement `Schema` by hand"
                )))
            })?;
        }
        Ok(out)
    }
}

/// Consume an attribute's `= value` or `(...)`, if it has one
fn skip_meta(meta: &syn::meta::ParseNestedMeta) -> syn::Result<()> {
    if meta.input.peek(Token![=]) {
        meta.value()?.parse::<syn::Expr>()?;
    } else if meta.input.peek(syn::token::Paren) {
        let content;
        syn::parenthesized!(content in meta.input);
        content.parse::<TokenStream>()?;
    }
    Ok(())
}
