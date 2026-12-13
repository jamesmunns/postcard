//! The `Schema` impls of the schema table types, written by hand as this crate
//! can't use its own derive. `tests/verify_impls.rs` checks them.

use super::{names, NameRef, SchemaTable, SchemaTableRef, TableField};
use postcard_schema::{
    schema::{Data, DataModelType as D, NamedField as F, Variant as V},
    Schema,
};

const U32: &D = &D::U32;
const MAX_LEN: &D = <Option<u64> as Schema>::SCHEMA;
const U32S: &D = &D::seq(U32, None);

const fn unit(name: &'static str) -> V {
    V::new(name, Data::Unit)
}

impl Schema for NameRef {
    const SCHEMA: &'static D = &D::structure(
        "NameRef",
        Data::Struct(&[&F::new("offset", U32), &F::new("len", U32)]),
    );
}

impl Schema for TableField {
    const SCHEMA: &'static D = &D::structure(
        "TableField",
        Data::Struct(&[&F::new("name", NameRef::SCHEMA), &F::new("ty", U32)]),
    );
}

const DATA: &D = &D::enumeration(
    names::DATA,
    &[
        &unit("Unit"),
        &V::new("Newtype", Data::Newtype(U32)),
        &V::new("Tuple", Data::Newtype(U32S)),
        &V::new("Struct", Data::Newtype(&D::seq(TableField::SCHEMA, None))),
    ],
);

const MAX_LEN_FIELD: &F = &F::new("max_len", MAX_LEN);
const NAME_FIELD: &F = &F::new("name", NameRef::SCHEMA);
const DATA_FIELD: &F = &F::new("data", DATA);

const VARIANT: &D = &D::structure(names::VARIANT, Data::Struct(&[NAME_FIELD, DATA_FIELD]));

const NODE: &D = &D::enumeration(
    names::NODE,
    &[
        &unit("Bool"),
        &unit("I8"),
        &unit("U8"),
        &unit("I16"),
        &unit("I32"),
        &unit("I64"),
        &unit("I128"),
        &unit("U16"),
        &unit("U32"),
        &unit("U64"),
        &unit("U128"),
        &unit("F32"),
        &unit("F64"),
        &unit("Char"),
        &V::new("String", Data::Struct(&[MAX_LEN_FIELD])),
        &V::new("ByteArray", Data::Struct(&[MAX_LEN_FIELD])),
        &V::new("Option", Data::Newtype(U32)),
        &unit("Unit"),
        &V::new(
            "Seq",
            Data::Struct(&[&F::new("element", U32), MAX_LEN_FIELD]),
        ),
        &V::new("Tuple", Data::Newtype(U32S)),
        &V::new(
            "Map",
            Data::Struct(&[&F::new("key", U32), &F::new("val", U32), MAX_LEN_FIELD]),
        ),
        &V::new("Struct", Data::Struct(&[NAME_FIELD, DATA_FIELD])),
        &V::new(
            "Enum",
            Data::Struct(&[NAME_FIELD, &F::new("variants", &D::seq(VARIANT, None))]),
        ),
        &V::new(
            "Array",
            Data::Struct(&[&F::new("element", U32), &F::new("len", &D::U64)]),
        ),
    ],
);

/// The schema of every form of a schema table
const TABLE: &D = &D::structure(
    names::TABLE,
    Data::Struct(&[
        &F::new("version", U32),
        &F::new("roots", U32S),
        &F::new("nodes", &D::seq(NODE, None)),
        &F::new("names", &D::string(None)),
    ]),
);

impl Schema for SchemaTableRef<'_> {
    const SCHEMA: &'static D = TABLE;
}

impl<
        const ROOTS: usize,
        const NODES: usize,
        const CHILDREN: usize,
        const VARIANTS: usize,
        const FIELDS: usize,
        const NAME_BYTES: usize,
    > Schema for SchemaTable<ROOTS, NODES, CHILDREN, VARIANTS, FIELDS, NAME_BYTES>
{
    const SCHEMA: &'static D = TABLE;
}

#[cfg(any(feature = "std", feature = "alloc"))]
mod owned {
    use super::super::{
        OwnedSchemaTable, OwnedTableData, OwnedTableNode, OwnedTableVariant, RawOwnedSchemaTable,
    };
    use super::{DATA, NODE, TABLE, VARIANT};
    use postcard_schema::{schema::DataModelType as D, Schema};

    impl Schema for OwnedSchemaTable {
        const SCHEMA: &'static D = TABLE;
    }

    impl Schema for RawOwnedSchemaTable {
        const SCHEMA: &'static D = TABLE;
    }

    impl Schema for OwnedTableNode {
        const SCHEMA: &'static D = NODE;
    }

    impl Schema for OwnedTableData {
        const SCHEMA: &'static D = DATA;
    }

    impl Schema for OwnedTableVariant {
        const SCHEMA: &'static D = VARIANT;
    }
}
