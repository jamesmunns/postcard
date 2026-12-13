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
        let schema_attr = parse_schema_attr(&field.attrs)?;
        let attrs = SerdeAttrs::parse(&field.attrs, Place::Field)?;
        let schema = match (schema_attr, attrs.custom_with) {
            // The derive can't see what a `with` function writes, so the type
            // for the field's schema has to be given.
            (None, true) => {
                // Point at the field, not the `with` value: `#[serde_as]` from
                // serde_with writes the `with` itself, and its span is the
                // struct's `#[serde_as]` line, which doesn't say which field is
                // wrong.
                let field_span = match &field.ident {
                    Some(name) => name.span(),
                    None => field.ty.span(),
                };
                return Err(syn::Error::new(
                    field_span,
                    "#[derive(Schema)] can't tell what this field serializes as, give the \
                     field's schema with #[postcard(schema = Type)], or use \
                     #[postcard(schema = _)] if it serializes the same as the field's type",
                ));
            }
            // Without a `with` function, the field type's schema is already
            // right, so a given schema could only be wrong. `serde_bytes`
            // counts as a `with` function here.
            (Some(schema_ty), false) if !attrs.serde_bytes => {
                return Err(syn::Error::new(
                    schema_ty.span(),
                    "#[postcard(schema = ...)] is only for fields with #[serde(with = ...)], \
                     #[serde(serialize_with = ...)] or #[serde(deserialize_with = ...)]",
                ));
            }
            // `#[postcard(schema = _)]` means the field type's own schema.
            (Some(syn::Type::Infer(_)), _) => {
                quote_spanned!(field.span()=> <#ty as #postcard_schema::Schema>::SCHEMA)
            }
            (Some(schema_ty), _) => {
                quote_spanned!(field.span()=> <#schema_ty as #postcard_schema::Schema>::SCHEMA)
            }
            (None, false) if attrs.serde_bytes => {
                quote_spanned!(field.span()=> <#ty as #postcard_schema::__private::SerdeBytes>::SCHEMA)
            }
            (None, false) => {
                quote_spanned!(field.span()=> <#ty as #postcard_schema::Schema>::SCHEMA)
            }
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

/// Reject any `#[postcard(...)]` attribute. Variants don't take any.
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

/// Parse a field's `#[postcard(...)]` attributes, of which `schema = Type` is
/// currently the only one, and return its type.
fn parse_schema_attr(attrs: &[syn::Attribute]) -> syn::Result<Option<syn::Type>> {
    let mut schema = None;
    for attr in attrs.iter().filter(|a| a.path().is_ident("postcard")) {
        attr.parse_nested_meta(|meta| {
            // #[postcard(schema = Type)]
            if meta.path.is_ident("schema") {
                let ty = meta.value()?.parse::<syn::Type>()?;
                if schema.is_some() {
                    return Err(meta.error("duplicate #[postcard(schema = ...)]"));
                }
                schema = Some(ty);
                return Ok(());
            }
            Err(meta.error("unsupported #[postcard] attribute"))
        })?;
    }
    Ok(schema)
}

/// The parts of `#[serde(...)]` attributes that change a derived schema
#[derive(Default)]
struct SerdeAttrs {
    rename: Option<String>,
    /// The field has `#[serde(with = "serde_bytes")]`
    serde_bytes: bool,
    /// The field has a `with`, `serialize_with` or `deserialize_with` other
    /// than `with = "serde_bytes"`
    custom_with: bool,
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
                        // `generate_field` checks this against
                        // `#[postcard(schema)]`.
                        out.custom_with = true;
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
