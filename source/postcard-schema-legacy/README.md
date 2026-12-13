# postcard-schema-legacy

Keys and schemas of older versions of
[`postcard-schema`](https://crates.io/crates/postcard-schema), for talking to
peers built with postcard-schema 0.2 (postcard-rpc 0.11 and 0.12) or
postcard-schema-ng 0.4 (temperance 2.1 and 2.2, nprpc). New code doesn't need
this crate.

The `key_v2` module is always available. The `schema-v0_2` and `schema-ng-v0_4`
features convert the schemas those versions send into the current
postcard-schema's owned types.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.
