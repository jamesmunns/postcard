# postcard-schema-table

Schema tables: the form in which one or more
[`postcard-schema`](https://crates.io/crates/postcard-schema) schemas are sent
over the wire.

Schema tables de-duplicate common fragments (sub types, strings, etc.), and
implement the `Serialize` and `Schema` traits.

The `schema_table!` macro can be used to build a schema table at compile
time, and the `schema_table_bytes!` macro builds the schema table AND
serializes it to its postcard encoding at compile time.

With the `alloc` or `std` feature enabled, the `OwnedSchemaTable` can be
`Deserialize`d from wire data, and turned back into an array of schemas
using the `OwnedSchemaTable::decode()` method.

```rust
use postcard_schema::Schema;
use postcard_schema_table::{schema_table, schema_table_bytes, OwnedSchemaTable};

#[derive(Schema)]
struct Read {
    channel: u8,
}

// Built and serialized at compile time
const BYTES: &[u8] = schema_table_bytes!(Read, Option<Read>).as_slice();

// Built at compile time, serialized at runtime
let bytes = postcard::to_vec(&schema_table!(Read, Option<Read>)).unwrap();

// These match
assert_eq!(BYTES, bytes);

// Received, then checked and expanded, within the default limits
let table: OwnedSchemaTable = postcard::from_bytes(&bytes).unwrap();
let schemas = table.decode().unwrap();
assert_eq!(schemas[0], Read::SCHEMA.into());
```

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.
