//! ## Schema types
//!
//! The types in this module are used to define the schema of a given data type.
//!
//! The **Postcard Data Model** is the **Serde Data Model**: a [`DataModelType`]
//! records the serde calls that a type's `Serialize` implementation makes.
//!
//! ## Borrowed vs Owned
//!
//! For reasons that have to do with allowing for arbitrarily sized and nested
//! schemas that can be created at compile/const time, as well as being usable
//! in `no-std` contexts, the schema types in this module are implemented using
//! a LOT of `&'static` references.
//!
//! That suits const and `no-std` code, but a schema built at runtime, such as
//! one received from a peer, can't be made of `&'static` references. The owned
//! copies in this module, such as [`OwnedDataModelType`], hold those instead.
//! Each converts `From` its borrowed counterpart.
//!
//! Neither form implements serde's `Serialize` or `Deserialize`: a schema is
//! sent as a schema table instead, with the
//! [postcard-schema-table](https://docs.rs/postcard-schema-table) crate.

#[cfg(any(feature = "std", feature = "alloc"))]
mod fmt;

/// This enum lists which of the Data Model Types apply to a given type. This describes how the
/// type is encoded on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DataModelType {
    /// The `bool` Serde Data Model Type
    Bool,

    /// The `i8` Serde Data Model Type
    I8,

    /// The `u8` Serde Data Model Type
    U8,

    /// A variably encoded i16
    I16,

    /// A variably encoded i32
    I32,

    /// A variably encoded i64
    I64,

    /// A variably encoded i128
    I128,

    /// A variably encoded u16
    U16,

    /// A variably encoded u32
    U32,

    /// A variably encoded u64
    U64,

    /// A variably encoded u128
    U128,

    /// The `f32` Serde Data Model Type
    F32,

    /// The `f64` Serde Data Model Type
    F64,

    /// The `char` Serde Data Model Type
    Char,

    /// The `String` Serde Data Model Type
    #[non_exhaustive]
    String {
        /// Maximum length (in bytes) of the string
        max_len: Option<usize>,
    },

    /// The `&[u8]` Serde Data Model Type
    #[non_exhaustive]
    ByteArray {
        /// Maximum length of byte array
        max_len: Option<usize>,
    },

    /// The `Option<T>` Serde Data Model Type
    Option(&'static Self),

    /// The `()` Serde Data Model Type
    Unit,

    /// The "Sequence" Serde Data Model Type
    #[non_exhaustive]
    Seq {
        /// Element type of the sequence
        element: &'static Self,
        /// Maximum length of the sequence
        max_len: Option<usize>,
    },

    /// The "Tuple" Serde Data Model Type
    Tuple(&'static [&'static Self]),

    /// The "Map" Serde Data Model Type
    #[non_exhaustive]
    Map {
        /// The map "Key" type
        key: &'static Self,
        /// The map "Value" type
        val: &'static Self,
        /// Maximum length of K:V pairs
        max_len: Option<usize>,
    },

    /// One of the struct Serde Data Model types
    #[non_exhaustive]
    Struct {
        /// The name of this struct
        name: &'static str,
        /// The data contained in this struct
        data: Data,
    },

    /// The "Enum" Serde Data Model Type (which contains any of the "Variant" types)
    #[non_exhaustive]
    Enum {
        /// The name of this enum
        name: &'static str,
        /// The variants contained in this enum
        variants: &'static [&'static Variant],
    },
}

/// Constructors for the kinds that hold data
///
/// These kinds are `#[non_exhaustive]`, so that new information can be added to
/// them without a breaking change. Outside this crate they're built with these
/// functions, which all work in const context, and matched with `..`.
impl DataModelType {
    /// A [`String`](Self::String), with an optional maximum length in bytes
    pub const fn string(max_len: Option<usize>) -> Self {
        Self::String { max_len }
    }

    /// A [`ByteArray`](Self::ByteArray), with an optional maximum length
    pub const fn byte_array(max_len: Option<usize>) -> Self {
        Self::ByteArray { max_len }
    }

    /// A [`Seq`](Self::Seq) of `element`, with an optional maximum length
    pub const fn seq(element: &'static Self, max_len: Option<usize>) -> Self {
        Self::Seq { element, max_len }
    }

    /// A [`Map`](Self::Map) from `key` to `val`, with an optional maximum
    /// number of entries
    pub const fn map(key: &'static Self, val: &'static Self, max_len: Option<usize>) -> Self {
        Self::Map { key, val, max_len }
    }

    /// A [`Struct`](Self::Struct) named `name`, holding `data`
    pub const fn structure(name: &'static str, data: Data) -> Self {
        Self::Struct { name, data }
    }

    /// An [`Enum`](Self::Enum) named `name`, with `variants`
    pub const fn enumeration(name: &'static str, variants: &'static [&'static Variant]) -> Self {
        Self::Enum { name, variants }
    }
}

const fn arr_max_size(data_model_types: &[&DataModelType]) -> Option<usize> {
    let mut idx = 0;
    let mut sum = 0;
    while idx < data_model_types.len() {
        let Some(size) = data_model_types[idx].max_size() else {
            return None;
        };
        let Some(total) = size.checked_add(sum) else {
            return None;
        };
        sum = total;
        idx += 1;
    }
    Some(sum)
}

pub(crate) const fn size_as_varint_usize(n: usize) -> usize {
    if n == 0 {
        return 1;
    }
    let ttl_bits = usize::BITS as usize;
    let ldg_bits = n.leading_zeros() as usize;
    let used_bits = ttl_bits - ldg_bits;
    used_bits.div_ceil(7)
}

macro_rules! max_size_dmt {
    ($kind:ty) => {
        impl $kind {
            /// Max serialized size
            ///
            /// This is `None` if there is no maximum, or if it doesn't fit in a `usize`.
            pub const fn max_size(&self) -> Option<usize> {
                use $kind::*;
                match self {
                    Bool => Some(1),
                    I8 => Some(1),
                    U8 => Some(1),
                    I16 => Some(postcard_core::varint::varint_max::<i16>()),
                    I32 => Some(postcard_core::varint::varint_max::<i32>()),
                    I64 => Some(postcard_core::varint::varint_max::<i64>()),
                    I128 => Some(postcard_core::varint::varint_max::<i128>()),
                    U16 => Some(postcard_core::varint::varint_max::<u16>()),
                    U32 => Some(postcard_core::varint::varint_max::<i32>()),
                    U64 => Some(postcard_core::varint::varint_max::<u64>()),
                    U128 => Some(postcard_core::varint::varint_max::<u128>()),
                    F32 => Some(4),
                    F64 => Some(8),
                    Char => Some(5),
                    String { max_len } | ByteArray { max_len } => {
                        if let Some(len) = max_len {
                            len.checked_add(size_as_varint_usize(*len))
                        } else {
                            None
                        }
                    }
                    Option(data_model_type) => {
                        if let Some(len) = data_model_type.max_size() {
                            len.checked_add(1)
                        } else {
                            None
                        }
                    }
                    Unit => Some(0),
                    Seq { element, max_len } => {
                        let Some(len) = max_len else {
                            return None;
                        };
                        let Some(size) = element.max_size() else {
                            return None;
                        };
                        let Some(elements) = size.checked_mul(*len) else {
                            return None;
                        };
                        elements.checked_add(size_as_varint_usize(*len))
                    }
                    Tuple(data_model_types) => arr_max_size(data_model_types),
                    Map { key, val, max_len } => {
                        let Some(len) = max_len else {
                            return None;
                        };
                        let Some(ksize) = key.max_size() else {
                            return None;
                        };
                        let Some(vsize) = val.max_size() else {
                            return None;
                        };
                        let Some(pair) = ksize.checked_add(vsize) else {
                            return None;
                        };
                        let Some(pairs) = pair.checked_mul(*len) else {
                            return None;
                        };
                        pairs.checked_add(size_as_varint_usize(*len))
                    }
                    Struct { name: _, data } => data.max_size(),
                    Enum { name: _, variants } => {
                        let mut idx = 0;

                        // So, if an enum has zero variants, we can't actually
                        // really serialize or deserialize it, because it is
                        // uninhabited! I guess logically the max len is then
                        // also zero?
                        let disc = if variants.is_empty() {
                            0
                        } else {
                            size_as_varint_usize(variants.len() - 1)
                        };
                        let mut max = 0;
                        while idx < variants.len() {
                            let Some(size) = variants[idx].data.max_size() else {
                                return None;
                            };
                            if size > max {
                                max = size;
                            }
                            idx += 1;
                        }
                        max.checked_add(disc)
                    }
                }
            }
        }
    };
}
max_size_dmt!(DataModelType);

/// The contents of a struct or enum variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Data {
    /// The "Unit Struct" or "Unit Variant" Serde Data Model Type
    Unit,

    /// The "Newtype Struct" or "Newtype Variant" Serde Data Model Type
    Newtype(&'static DataModelType),

    /// The "Tuple Struct" or "Tuple Variant" Serde Data Model Type
    Tuple(&'static [&'static DataModelType]),

    /// The "Struct" or "Struct Variant" Serde Data Model Type
    Struct(&'static [&'static NamedField]),
}

impl Data {
    /// Max serialized size
    ///
    /// This is `None` if there is no maximum, or if it doesn't fit in a `usize`.
    pub const fn max_size(&self) -> Option<usize> {
        match self {
            Data::Unit => Some(0),
            Data::Newtype(data_model_type) => data_model_type.max_size(),
            Data::Tuple(data_model_types) => arr_max_size(data_model_types),
            Data::Struct(named_fields) => {
                let mut idx = 0;
                let mut sum = 0;
                while idx < named_fields.len() {
                    let Some(size) = named_fields[idx].ty.max_size() else {
                        return None;
                    };
                    let Some(total) = size.checked_add(sum) else {
                        return None;
                    };
                    sum = total;
                    idx += 1;
                }
                Some(sum)
            }
        }
    }
}

/// This represents a named struct field.
///
/// For example, in `struct Ex { a: u32 }` the field `a` would be reflected as
/// `NamedField { name: "a", ty: DataModelType::U32 }`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct NamedField {
    /// The name of this field
    pub name: &'static str,
    /// The type of this field
    pub ty: &'static DataModelType,
}

impl NamedField {
    /// A field named `name`, of type `ty`
    pub const fn new(name: &'static str, ty: &'static DataModelType) -> Self {
        Self { name, ty }
    }
}

/// An enum variant e.g. `T::Bar(...)`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Variant {
    /// The name of this variant
    pub name: &'static str,
    /// The data contained in this variant
    pub data: Data,
}

impl Variant {
    /// A variant named `name`, holding `data`
    pub const fn new(name: &'static str, data: Data) -> Self {
        Self { name, data }
    }
}

#[cfg(any(feature = "std", feature = "alloc"))]
mod owned;
#[cfg(any(feature = "std", feature = "alloc"))]
pub use owned::{OwnedData, OwnedDataModelType, OwnedNamedField, OwnedVariant};
