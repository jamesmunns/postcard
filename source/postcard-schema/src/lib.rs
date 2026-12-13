#![cfg_attr(not(any(test, feature = "std")), no_std)]
#![warn(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]
//! # Postcard Schema
//!
//! Schemas and keys for types sent with [postcard]. See the
//! [postcard-schema specification] for more details.
//!
//! A schema ([`DataModelType`]) is a description of how a type is serialized
//! or deserialized by `serde`. The [`Schema`] trait holds a type's schema as an
//! associated constant, built at compile time.
//!
//! `#[derive(Schema)]` can be used to implement the [`Schema`] trait for types.
//!
//! A [`Key`] is an 8-byte compile time hash of [`key::Item`]s, which can
//! include strings and type schemas. These keys can be used to cross-check that
//! two applications have a common understanding of types, or be used to assign
//! unique "method" IDs in a deterministic way.
//!
//! A matching key should not be considered a security boundary. It is built
//! from a non-cryptographic hash, and can easily be falsified.
//!
//! ```rust
//! # #[cfg(feature = "derive")] {
//! use postcard_schema::{Item, Key, Options, Schema};
//!
//! #[derive(Schema)]
//! struct Read {
//!     channel: u8,
//! }
//!
//! const READ: Key = Key::new(
//!     &Options::DEFAULT,
//!     &[Item::String("read"), Item::Schema(Read::SCHEMA)],
//! );
//! # }
//! ```
//!
//! With the `alloc` or `std` feature, the `Owned*` types in [`schema`] hold a
//! schema built at runtime, such as one received over the wire, and
//! [`Key::new_owned`] can be used to compute keys from `Owned*` types.
//!
//! ## Serializing Schemas
//!
//! One or more schemas can be sent over the wire as a [schema table](table).
//!
//! Schema tables de-duplicate common fragments (sub types, strings, etc.), and
//! implement the `Serialize` and `Schema` traits.
//!
//! The [`schema_table!`] macro can be used to build a schema table at compile
//! time, and the [`schema_table_bytes!`] macro builds the schema table AND
//! serializes it to its postcard encoding at compile time.
//!
//! With the `alloc` or `std` feature enabled, the [`OwnedSchemaTable`] can be
//! `Deserialize`d from wire data, and turned back into an array of schemas
//! using the [`OwnedSchemaTable::decode()`] method.
//!
//! ```rust
//! # #[cfg(all(feature = "derive", feature = "std"))] {
//! use postcard_schema::{
//!     schema_table, schema_table_bytes, OwnedSchemaTable, Schema,
//! };
//!
//! #[derive(Schema)]
//! struct Read {
//!     channel: u8,
//! }
//!
//! // Built and serialized at compile time
//! const BYTES: &[u8] = schema_table_bytes!(Read, Option<Read>).as_slice();
//!
//! // Built at compile time, serialized at runtime
//! let bytes = postcard::to_vec(&schema_table!(Read, Option<Read>)).unwrap();
//!
//! // These match
//! assert_eq!(BYTES, bytes);
//!
//! // Received, then checked and expanded, within the default limits
//! let table: OwnedSchemaTable = postcard::from_bytes(&bytes).unwrap();
//! let schemas = table.decode().unwrap();
//! assert_eq!(schemas[0], Read::SCHEMA.into());
//! # }
//! ```
//!
//! ## Verifying `Schema` implementations
//!
//! A hand-written `Schema` implementation that disagrees with its type's actual
//! serde implementations would calculate incorrect keys and would perform
//! incorrect decoding. With the `alloc` or `std` features active, a [`verify`]
//! method can be used to check a type's schema against sample values. The
//! [`verify_all`] method can also be sure that the entire [`Schema`] has been
//! exercised by tests.
//!
//! # Features
//!
//! | Feature            | Enables                                                                         |
//! |---                 |---                                                                              |
//! | `derive`           | `#[derive(Schema)]`                                                             |
//! | `alloc`            | the `Owned*` schema types, [`verify`], and `Schema` for `alloc` types           |
//! | `std`              | what `alloc` enables, `Schema` for `std` types, and the owned [`max_len`] types |
//! | `defmt-v1`         | `defmt::Format` for [`Key`]                                                     |
//! | `chrono-v0_4`, ... | `Schema` for that version of that crate's types (see `Cargo.toml`)              |
//!
//! # Talking to older peers
//!
//! The [`legacy`] module, behind its own features, is only for talking to peers
//! built with an older version. New code doesn't need it.
//!
//! | Feature                 | Enables                                                                           |
//! |---                      |---                                                                                |
//! | `legacy-key-v2`         | [`legacy::key_v2`], to compute the version 2 keys that older peers use            |
//! | `legacy-schema-v0_2`    | [`legacy::v0_2`], to read the schemas that postcard-schema 0.2 devices send       |
//! | `legacy-schema-ng-v0_4` | [`legacy::ng_v0_4`], to read the schemas that postcard-schema-ng 0.4 devices send |
//!
//! [postcard]: https://docs.rs/postcard
//! [postcard-schema specification]: https://postcard.rs/schema/0.1/
//! [`DataModelType`]: schema::DataModelType
//! [`verify`]: verify::verify
//! [`verify_all`]: verify::verify_all

mod impls;
pub mod key;
#[cfg(any(
    feature = "legacy-key-v2",
    feature = "legacy-schema-v0_2",
    feature = "legacy-schema-ng-v0_4"
))]
#[cfg_attr(
    docsrs,
    doc(cfg(any(
        feature = "legacy-key-v2",
        feature = "legacy-schema-v0_2",
        feature = "legacy-schema-ng-v0_4"
    )))
)]
pub mod legacy;
pub mod schema;
pub mod table;

pub use key::{Item, Key, Options};
#[cfg(any(feature = "std", feature = "alloc"))]
pub use table::OwnedSchemaTable;
#[cfg(any(feature = "std", feature = "alloc"))]
pub mod verify;

/// Types with a fixed upper bound
///
/// The schemas of these types carry the maximum length, which is part of a key
/// when the maximum lengths option
/// ([`Options::max_len`](key::Options::max_len)) is enabled.
pub mod max_len {
    #[cfg(feature = "std")]
    pub use crate::impls::builtins_maxlen::std::{MaxLenBytes, MaxLenString};
    pub use crate::impls::builtins_maxlen::{MaxLenByteSlice, MaxLenStr, TooLong};
}

/// Derive [`Schema`] for a struct or enum
///
/// # Examples
///
/// ```
/// use postcard_schema::Schema;
///
/// #[derive(Schema)]
/// struct Point {
///     x: i32,
///     y: i32,
/// }
/// ```
///
/// # Attributes
///
/// ## `#[serde(rename = "name")]`
///
/// The names of fields, containers, and variants in derived schemas respect
/// `#[serde(rename = "name")]` attributes.
///
/// Other forms of renaming, such as `#[serde(rename(serialize = "ser_name"))]`
/// or `#[serde(rename_all = "...")]`, are compile errors.
///
/// ## `#[serde(with = "serde_bytes")]`
///
/// Fields marked `#[serde(with = "serde_bytes")]` have a
/// [`ByteArray`](schema::DataModelType::ByteArray) schema, as `serde_bytes`
/// serializes them as bytes. This works for `[u8]`, `[u8; N]`, `Vec<u8>`, and
/// references, `Box`es, `Cow`s and `Option`s of these.
///
/// ## Other `#[serde(...)]` attributes
///
/// These attributes don't change what serde serializes, so the derive accepts
/// and ignores them: `alias`, `borrow`, `bound`, `crate`, `default`,
/// `deny_unknown_fields` and `expecting`.
///
/// Any other `#[serde(...)]` attribute is a compile error, as the derived
/// schema wouldn't match what serde writes. That includes `rename_all`,
/// `transparent`, `flatten`, `skip` and `untagged`. Implement [`Schema`] by
/// hand for these types.
///
/// A field with `with` (other than `serde_bytes`), `serialize_with` or
/// `deserialize_with` needs its schema given with
/// [`#[postcard(schema = ...)]`](#postcardschema--).
///
/// ```compile_fail
/// use postcard_schema::Schema;
///
/// #[derive(Schema)]
/// #[serde(rename_all = "camelCase")]
/// struct Point {
///     x_pos: i32,
/// }
/// ```
///
/// ```compile_fail
/// use postcard_schema::Schema;
///
/// #[derive(Schema)]
/// struct Point {
///     x: i32,
///     #[serde(skip)]
///     y: i32,
/// }
/// ```
///
/// ## `#[postcard(schema = ...)]`
///
/// The derive can't tell what a `#[serde(with = "...")]`, `serialize_with` or
/// `deserialize_with` serializes a field as, so the field needs a
/// `#[postcard(schema = Type)]` annotation, which gives it `Type`'s schema.
///
/// Use `#[postcard(schema = _)]` when it serializes the same as the field's own
/// type would. `schema` is only allowed on a field using a `with*` attr, and
/// the field's other `#[serde(...)]` attributes are checked for disallowed
/// attrs as usual.
///
/// The derive trusts the given schema, so it is recommended to test it with
/// [`verify`](verify::verify) to ensure your `schema = ...` assertion is
/// correct.
///
/// Using an incorrect schema will not lead to undefined behavior/unsafety, but
/// may lead to incorrectly processed data (e.g. treating an `f32` as a
/// `[u8; 4]`), or serialization/deserialization failing in unexpected ways.
///
/// ```
/// # #[cfg(feature = "std")] {
/// use postcard_schema::Schema;
/// # mod as_string {
/// #     pub fn serialize<S: serde::Serializer>(v: &u64, s: S) -> Result<S::Ok, S::Error> {
/// #         s.collect_str(v)
/// #     }
/// # }
///
/// #[derive(Schema)]
/// struct Reading {
///     // `as_string` serializes the number as a string
///     #[serde(with = "as_string")]
///     #[postcard(schema = String)]
///     id: u64,
/// }
/// # }
/// ```
///
/// ```compile_fail
/// use postcard_schema::Schema;
///
/// #[derive(Schema)]
/// struct Reading {
///     // Without a `with`, the field's own schema is already right
///     #[postcard(schema = String)]
///     id: u64,
/// }
/// ```
///
/// ## `#[postcard(crate = ...)]`
///
/// The `#[postcard(crate = ...)]` attribute can be used to specify a path to
/// the `postcard_schema` crate instance to use when referring to [`Schema`]
/// and [schema types](schema) from generated code. This is normally only
/// applicable when invoking re-exported derives from a different crate.
///
/// ```
/// # use postcard_schema::Schema;
/// use postcard_schema as reexported_postcard_schema;
///
/// #[derive(Schema)]
/// #[postcard(crate = reexported_postcard_schema)]
/// struct Point {
///     x: i32,
///     y: i32,
/// }
/// ```
///
/// ## `#[postcard(bound = ...)]`
///
/// The `#[postcard(bound = ...)]` attribute can be used to overwrite the
/// default bounds when deriving [`Schema`]. The default bounds are `T: Schema`
/// for each type parameter `T`.
///
/// ```
/// # use postcard_schema::Schema;
/// #[derive(Schema)]
/// #[postcard(bound = "")]
/// struct Foo<F: Bar, T: Schema>(F::Wrap<T>);
///
/// trait Bar {
///     type Wrap<T: Schema>: Schema;
/// }
///
/// struct NoSchema;
/// impl Bar for NoSchema {
///     type Wrap<T: Schema> = Option<T>;
/// }
///
/// Foo::<NoSchema, u8>::SCHEMA;
/// ```
///
/// Any other `#[postcard(...)]` attribute is a compile error, on the container,
/// a variant, or a field.
///
/// ```compile_fail
/// use postcard_schema::Schema;
///
/// #[derive(Schema)]
/// struct Point {
///     #[postcard(bogus)]
///     x: i32,
/// }
/// ```
#[cfg(feature = "derive")]
pub use postcard_derive::Schema;

/// Not public API: used by `#[derive(Schema)]`
#[doc(hidden)]
pub mod __private {
    use crate::schema::DataModelType;

    /// The schema of a field marked `#[serde(with = "serde_bytes")]`
    ///
    /// Implemented for the types `serde_bytes` serializes as bytes.
    pub trait SerdeBytes {
        const SCHEMA: &'static DataModelType;
    }

    impl SerdeBytes for [u8] {
        const SCHEMA: &'static DataModelType = &DataModelType::ByteArray { max_len: None };
    }

    impl<const N: usize> SerdeBytes for [u8; N] {
        const SCHEMA: &'static DataModelType = &DataModelType::ByteArray { max_len: Some(N) };
    }

    impl<T: SerdeBytes + ?Sized> SerdeBytes for &T {
        const SCHEMA: &'static DataModelType = T::SCHEMA;
    }

    impl<T: SerdeBytes + ?Sized> SerdeBytes for &mut T {
        const SCHEMA: &'static DataModelType = T::SCHEMA;
    }

    impl<T: SerdeBytes> SerdeBytes for Option<T> {
        const SCHEMA: &'static DataModelType = &DataModelType::Option(T::SCHEMA);
    }

    #[cfg(any(feature = "alloc", feature = "std"))]
    mod alloc_impls {
        extern crate alloc;
        use super::SerdeBytes;
        use crate::schema::DataModelType;
        use alloc::{
            borrow::{Cow, ToOwned},
            boxed::Box,
            vec::Vec,
        };

        impl SerdeBytes for Vec<u8> {
            const SCHEMA: &'static DataModelType = &DataModelType::ByteArray { max_len: None };
        }

        impl<T: SerdeBytes + ?Sized> SerdeBytes for Box<T> {
            const SCHEMA: &'static DataModelType = T::SCHEMA;
        }

        impl<T: SerdeBytes + ToOwned + ?Sized> SerdeBytes for Cow<'_, T> {
            const SCHEMA: &'static DataModelType = T::SCHEMA;
        }
    }
}

/// A trait that represents a compile time calculated schema
pub trait Schema {
    /// A recursive data structure that describes the schema of the given
    /// type.
    const SCHEMA: &'static schema::DataModelType;
}
