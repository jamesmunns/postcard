//! Encoding schema tables as postcard in const context
//!
//! This writes the same bytes as serializing a table with postcard, but in a
//! `const fn`, so a table's encoding can be a `static` byte array. A device can
//! then send its schemas without serializing them at runtime.
//!
//! Other crates can use [`ConstWriter`] to encode their own data around a
//! table, and [`SchemaTableRef::write_to()`] to write the table itself.

use super::{NameRef, SchemaTable, SchemaTableRef, TableData, TableNode};

/// Writes a limited subset of postcard encodings into a byte slice in const
/// context.
///
/// A `ConstWriter` doesn't fail when its buffer is full: it instead stops
/// writing and keeps counting. This lets the same `const fn` run twice: once
/// with [`ConstWriter::counting()`] to compute the encoded length, and once
/// into a buffer of exactly that length. This trick is used to "right size"
/// buffers in const context, and not have duplicate code for "counting" and
/// "encoding" passes.
///
/// Support is currently limited to functionality required to serialize a schema
/// table in const context.
///
/// ## Example
///
/// ```rust
/// use postcard_schema::table::ConstWriter;
///
/// const fn write(w: &mut ConstWriter<'_>) {
///     w.u32(300);
///     w.str("Hi!");
/// }
///
/// const LEN: usize = {
///     let mut w = ConstWriter::counting();
///     write(&mut w);
///     w.pos()
/// };
///
/// const BYTES: [u8; LEN] = {
///     let mut buf = [0; LEN];
///     let mut w = ConstWriter::new(&mut buf);
///     write(&mut w);
///     assert!(w.pos() == LEN, "wrong encoded length");
///     buf
/// };
///
/// assert_eq!(BYTES, [0xAC, 0x02, 0x03, b'H', b'i', b'!']);
/// ```
#[derive(Debug)]
pub struct ConstWriter<'a> {
    buf: &'a mut [u8],
    /// Number of bytes that have/would have been written so far. May exceed
    /// `buf.len()`.
    pos: usize,
}

impl<'a> ConstWriter<'a> {
    /// Creates a writer that writes into `buf`.
    pub const fn new(buf: &'a mut [u8]) -> Self {
        ConstWriter { buf, pos: 0 }
    }

    /// Creates a writer that writes nothing and only counts bytes that would
    /// have been written.
    pub const fn counting() -> ConstWriter<'static> {
        ConstWriter {
            buf: &mut [],
            pos: 0,
        }
    }

    /// Returns the number of bytes written, or that would have been
    /// written. This may be larger than the buffer.
    pub const fn pos(&self) -> usize {
        self.pos
    }

    /// Writes a single literal byte.
    pub const fn push(&mut self, b: u8) {
        if self.pos < self.buf.len() {
            self.buf[self.pos] = b;
        }
        self.pos += 1;
    }

    /// Writes a slice of literal bytes.
    pub const fn extend(&mut self, bs: &[u8]) {
        let mut i = 0;
        while i < bs.len() {
            self.push(bs[i]);
            i += 1;
        }
    }

    /// Encodes a `u32` as a `varint(u32)`.
    pub const fn u32(&mut self, n: u32) {
        // For encoding, there's no difference between `varint(u32)` and
        // `varint(u64)` for values `0..=u32::MAX`.
        self.varint(n as u64);
    }

    /// Encodes a `u64` as a `varint(u64)`.
    pub const fn u64(&mut self, n: u64) {
        self.varint(n);
    }

    /// Encodes the length of a sequence, `str`, or byte array. Written as a
    /// `varint(usize)`.
    pub const fn length(&mut self, n: usize) {
        // usize is at most 64 bits on every target Rust supports, there's no
        // difference between `varint(usize)` and `varint(u64)` for values
        // `0..=usize::MAX`.
        self.varint(n as u64);
    }

    /// Encodes a `str` with the `varint(usize)` length followed by the literal
    /// bytes of the `str`.
    pub const fn str(&mut self, s: &str) {
        self.length(s.len());
        self.extend(s.as_bytes());
    }

    /// Encodes a `varint(u64)`. This is also used for smaller varint values,
    /// including enum discriminants (`varint(u32)`) and various lengths
    /// (`varint(usize)`).
    const fn varint(&mut self, n: u64) {
        let mut n = n;
        loop {
            let b = (n & 0x7F) as u8;
            n >>= 7;
            if n == 0 {
                self.push(b);
                return;
            }
            self.push(b | 0x80);
        }
    }

    /// Encodes a `[u32]` with the `varint(usize)` length followed by
    /// `varint(u32)`s.
    const fn u32s(&mut self, ns: &[u32]) {
        self.length(ns.len());
        let mut i = 0;
        while i < ns.len() {
            self.u32(ns[i]);
            i += 1;
        }
    }

    /// Encodes a `NameRef` with `varint(u32)` offset and `varint(u32)` len.
    const fn name(&mut self, n: NameRef) {
        self.u32(n.offset);
        self.u32(n.len);
    }

    /// Encodes a `max_len` field as an `Option<u64>`
    const fn max_len(&mut self, m: Option<u64>) {
        match m {
            None => self.push(0),
            Some(n) => {
                self.push(1);
                self.u64(n);
            }
        }
    }

    /// Encodes a `TableData` enum.
    const fn data(&mut self, t: &SchemaTableRef<'_>, d: TableData) {
        // Encode the `varint(u32)` discriminant followed by the value (if any).
        match d {
            TableData::Unit => self.u32(0),
            TableData::Newtype(n) => {
                self.u32(1);
                self.u32(n);
            }
            TableData::Tuple(s) => {
                self.u32(2);
                self.u32s(t.children_of(s));
            }
            TableData::Struct(s) => {
                self.u32(3);
                let fields = t.fields_of(s);
                self.length(fields.len());
                let mut i = 0;
                while i < fields.len() {
                    self.name(fields[i].name);
                    self.u32(fields[i].ty);
                    i += 1;
                }
            }
        }
    }

    /// Encodes a `TableNode` enum.
    // schema[impl table.encoding]
    const fn node(&mut self, t: &SchemaTableRef<'_>, n: TableNode) {
        use TableNode as T;
        // Encode the `varint(u32)` discriminant followed by the value (if any).
        match n {
            T::Bool => self.u32(0x00),
            T::I8 => self.u32(0x01),
            T::U8 => self.u32(0x02),
            T::I16 => self.u32(0x03),
            T::I32 => self.u32(0x04),
            T::I64 => self.u32(0x05),
            T::I128 => self.u32(0x06),
            T::U16 => self.u32(0x07),
            T::U32 => self.u32(0x08),
            T::U64 => self.u32(0x09),
            T::U128 => self.u32(0x0A),
            T::F32 => self.u32(0x0B),
            T::F64 => self.u32(0x0C),
            T::Char => self.u32(0x0D),
            T::String { max_len } => {
                self.u32(0x0E);
                self.max_len(max_len);
            }
            T::ByteArray { max_len } => {
                self.u32(0x0F);
                self.max_len(max_len);
            }
            T::Option(inner) => {
                self.u32(0x10);
                self.u32(inner);
            }
            T::Unit => self.u32(0x11),
            T::Seq { element, max_len } => {
                self.u32(0x12);
                self.u32(element);
                self.max_len(max_len);
            }
            T::Tuple(s) => {
                self.u32(0x13);
                self.u32s(t.children_of(s));
            }
            T::Map { key, val, max_len } => {
                self.u32(0x14);
                self.u32(key);
                self.u32(val);
                self.max_len(max_len);
            }
            T::Struct { name, data } => {
                self.u32(0x15);
                self.name(name);
                self.data(t, data);
            }
            T::Enum { name, variants } => {
                self.u32(0x16);
                self.name(name);
                let variants = t.variants_of(variants);
                self.length(variants.len());
                let mut i = 0;
                while i < variants.len() {
                    self.name(variants[i].name);
                    self.data(t, variants[i].data);
                    i += 1;
                }
            }
            T::Array { element, len } => {
                self.u32(0x17);
                self.u32(element);
                self.u64(len);
            }
        }
    }

    /// Encodes a Schema Table.
    const fn table(&mut self, t: &SchemaTableRef<'_>) {
        self.u32(t.version);
        self.u32s(t.roots);
        // nodes, with their lists inline
        self.length(t.nodes.len());
        let mut i = 0;
        while i < t.nodes.len() {
            self.node(t, t.nodes[i]);
            i += 1;
        }
        self.str(t.names);
    }
}

impl SchemaTableRef<'_> {
    /// The length of this table's postcard encoding
    pub const fn encoded_len(&self) -> usize {
        let mut w = ConstWriter::counting();
        self.write_to(&mut w);
        w.pos()
    }

    /// Writes this table's postcard encoding to `w`.
    ///
    /// Use this to encode a table as part of a larger value in const context.
    pub const fn write_to(&self, w: &mut ConstWriter<'_>) {
        w.table(self);
    }
}

impl<
        const ROOTS: usize,
        const NODES: usize,
        const CHILDREN: usize,
        const VARIANTS: usize,
        const FIELDS: usize,
        const NAME_BYTES: usize,
    > SchemaTable<ROOTS, NODES, CHILDREN, VARIANTS, FIELDS, NAME_BYTES>
{
    /// The length of this table's postcard encoding
    pub const fn encoded_len(&self) -> usize {
        self.as_table_ref().encoded_len()
    }

    /// Writes this table's postcard encoding to `w`. See
    /// [`SchemaTableRef::write_to()`].
    pub const fn write_to(&self, w: &mut ConstWriter<'_>) {
        self.as_table_ref().write_to(w);
    }

    /// This table's postcard encoding, as an array
    ///
    /// Fails (at compile time, in const context) if `L` isn't
    /// [`SchemaTable::encoded_len()`]. Use [`schema_table_bytes!`] rather than
    /// calling this directly.
    ///
    /// [`schema_table_bytes!`]: crate::schema_table_bytes
    pub const fn to_bytes<const L: usize>(&self) -> [u8; L] {
        let mut buf = [0; L];
        let mut w = ConstWriter::new(&mut buf);
        self.write_to(&mut w);
        assert!(w.pos() == L, "wrong encoded length");
        buf
    }
}
