//! Checks the schema table types' hand-written `Schema` impls against their
//! serde impls, with `postcard_schema::verify`.

use postcard_schema::{
    verify::{verify_all, verify_serialize, Error},
    Schema,
};
use serde::{de::DeserializeOwned, Serialize};

/// Collects failures, so one run reports every impl that disagrees
#[derive(Default)]
struct Report(Vec<String>);

impl Report {
    /// Checks one value, which must reach every part of the schema
    #[track_caller]
    fn check<T>(&mut self, what: &str, value: T)
    where
        T: Schema + Serialize + DeserializeOwned,
    {
        self.check_all(what, &[value]);
    }

    /// Checks values that together reach every part of the schema
    #[track_caller]
    fn check_all<T>(&mut self, what: &str, values: &[T])
    where
        T: Schema + Serialize + DeserializeOwned,
    {
        if let Err(e) = verify_all(values) {
            self.fail(what, e);
        }
    }

    /// Only the serializing half, for types that can't be deserialized, or that
    /// borrow
    #[track_caller]
    fn check_ser<T>(&mut self, what: &str, value: &T)
    where
        T: Schema + Serialize + ?Sized,
    {
        if let Err(e) = verify_serialize(value) {
            self.fail(what, e);
        }
    }

    fn fail(&mut self, what: &str, e: Error) {
        self.0.push(format!("{what}: {e}"));
    }

    #[track_caller]
    fn finish(self) {
        assert!(
            self.0.is_empty(),
            "{} failures:\n{}",
            self.0.len(),
            self.0.join("\n")
        );
    }
}

/// The schema table types' hand-written `Schema` impls.
#[test]
fn schema_table() {
    use postcard_schema::verify::Coverage;
    use postcard_schema_table::{
        node::{
            NameRef, OwnedTableData, OwnedTableNode, OwnedTableVariant, Span, TableData as D,
            TableField, TableNode as N, TableVariant,
        },
        OwnedSchemaTable, RawOwnedSchemaTable, SchemaTableRef,
    };
    let name = NameRef { offset: 0, len: 1 };
    let span = Span { start: 0, len: 1 };
    let nodes = [
        N::Bool,
        N::I8,
        N::U8,
        N::I16,
        N::I32,
        N::I64,
        N::I128,
        N::U16,
        N::U32,
        N::U64,
        N::U128,
        N::F32,
        N::F64,
        N::Char,
        N::String { max_len: None },
        N::String { max_len: Some(3) },
        N::ByteArray { max_len: None },
        N::Option(0),
        N::Unit,
        N::Seq {
            element: 0,
            max_len: None,
        },
        N::Tuple(span),
        N::Map {
            key: 0,
            val: 1,
            max_len: None,
        },
        N::Struct {
            name,
            data: D::Unit,
        },
        N::Struct {
            name,
            data: D::Newtype(0),
        },
        N::Struct {
            name,
            data: D::Tuple(span),
        },
        N::Enum {
            name,
            variants: span,
        },
        N::Array { element: 0, len: 4 },
    ];
    let variants = [TableVariant {
        name,
        data: D::Struct(span),
    }];
    let fields = [TableField { name, ty: 0 }];
    let table = SchemaTableRef {
        version: 1,
        roots: &[0],
        nodes: &nodes,
        children: &[0],
        variants: &variants,
        fields: &fields,
        names: "a",
    };
    let mut coverage = Coverage::new::<SchemaTableRef>();
    coverage.add(&verify_serialize(&table).unwrap()).unwrap();
    coverage.check().unwrap();

    let mut r = Report::default();
    let raw = RawOwnedSchemaTable::from(table);
    r.check("RawOwnedSchemaTable", raw.clone());
    // the table is valid, so it's also an `OwnedSchemaTable`
    let owned: OwnedSchemaTable = raw.clone().validate().unwrap();
    r.check("OwnedSchemaTable", owned);
    // the parts of a table, on their own
    r.check_all::<OwnedTableNode>("OwnedTableNode", &raw.nodes);
    let datas: Vec<OwnedTableData> = raw
        .nodes
        .iter()
        .filter_map(|n| match n {
            OwnedTableNode::Struct { data, .. } => Some(data.clone()),
            _ => None,
        })
        .chain([OwnedTableData::Struct(vec![TableField { name, ty: 0 }])])
        .collect();
    r.check_all("OwnedTableData", &datas);
    let variants: Vec<OwnedTableVariant> = datas
        .iter()
        .map(|data| OwnedTableVariant {
            name,
            data: data.clone(),
        })
        .collect();
    r.check_all("OwnedTableVariant", &variants);
    r.check("NameRef", name);
    r.check("TableField", TableField { name, ty: 3 });
    // a const-built table serializes as a `SchemaTableRef`
    r.check_ser(
        "SchemaTable",
        &postcard_schema_table::schema_table!(Option<u8>, (u8, bool)),
    );
    r.finish();
}
