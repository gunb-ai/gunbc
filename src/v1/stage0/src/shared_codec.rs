//! A BINARY CODEC THAT KEEPS SHARED STRUCTURE SHARED (gunbc.design_ruling
//! `resolved_program_reuse_operator_ruled_2026_12_05`).
//!
//! The resolved program of a `gunbc run` is a graph of `Rc` allocations, and most of its size is
//! sharing: one symbol index and one intern table are a single `Rc` across every module, and type
//! environments and interfaces point at each other. serde's `rc` feature writes every `Rc` by
//! value and decodes each occurrence into a fresh allocation, which is why the earlier persisted
//! stores died (`gunbc.recurring_failure_mode` `typed_snapshot_serializes_shared_structure_by_value`):
//! the bytes are a multiple of the graph, and what comes back is a different graph that merely
//! compares equal.
//!
//! So this codec writes each `Rc` allocation ONCE. The first occurrence carries the value and takes
//! the next id in encounter order; every later occurrence of the same allocation is a back-reference
//! to that id. Decoding assigns ids in the same order and answers a back-reference with a clone of
//! the `Rc` it already built, so `Rc::ptr_eq` holds after a round trip exactly where it held before,
//! and two equal values that were separate allocations stay separate. An allocation with one strong
//! owner cannot be reached twice, so it is written without an id and the decoder keeps no slot for
//! it: the id table holds only what can be referenced again.
//!
//! A PERSISTENT COLLECTION IS SHARED STRUCTURE TOO, and writing each handle by value made the decoded
//! program a multiple of the resolved one (measured on the lab serve entry: the warm load peaked above
//! the resolve it replaced). An `im` collection is a handle on a tree of reference-counted nodes, and
//! the resolved program holds two kinds of sharing through it: many handles on ONE root (a table
//! reached from many owners), and many VERSIONS of one accumulator (a map per module, each the last
//! plus one entry), which share every subtree but the path the update copied. So a non-empty
//! collection takes an id like an `Rc`; a later handle on the same root (`ptr_eq`) is a back-reference;
//! and an `im::HashMap` version is written as a difference from an earlier version it shares nodes
//! with -- the entries that are not the same stored entry, and the keys it dropped -- which the
//! decoder applies to an O(1) clone of that version, so the decoded versions share nodes again. A
//! version is found through the address of its first entry, which a version and its predecessor share
//! when the update did not copy that node; an address match is never taken as sharing on its own.
//!
//! EVERY MALFORMED INPUT IS A TYPED REFUSAL, never a panic and never a plausible value: truncation,
//! an unknown tag, a back-reference to an id not yet assigned, a back-reference into an allocation
//! still being decoded (a cycle), a back-reference to an allocation of another type, invalid UTF-8,
//! a length larger than the remaining input, and bytes left over after the root. The envelope
//! (`seal` / `open`, and the streaming `seal_root_to` / `open_root_from` the store uses) adds the
//! format version, the request key the payload was stored under, and a SHA-256 of the payload. The
//! streaming pair never holds the payload in memory: it is written and read through a bounded buffer
//! and hashed as it passes, and a payload whose digest does not match is refused after decoding, the
//! decoded value discarded -- so a load costs the program it decodes and not the file besides.
//!
//! IMPLEMENTATIONS MUST WRITE AT LEAST ONE BYTE. A collection's length is refused when it exceeds the
//! bytes left, which is sound only if every element consumes input; `()` therefore writes a marker
//! byte, and so must any field-less type an implementation adds.
//!
//! CONSUMER (gunbc.design_argument::consumption): declared frontier. The seed's resolved-program
//! store (`v1_compiler.cli_run` `load_entry_for_functions`) encodes and decodes the resolved graph
//! through this module, and the emitter writes the implementations for generated types; both are
//! held changes named in `gunbc.shared_codec_seed_growth`. Until they land, only the tests below call
//! it.

use std::any::Any;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;
use std::hash::{BuildHasher, Hash};
use std::rc::Rc;


const RC_NEW: u8 = 0;
const RC_BACK: u8 = 1;
const RC_UNIQUE: u8 = 2;

const COLL_EMPTY: u8 = 0;
const COLL_FLAT: u8 = 1;
const COLL_NEW: u8 = 2;
const COLL_BACK: u8 = 3;
const COLL_DIFF: u8 = 4;

/// How many entries of a map are offered as the ways to find an earlier version of it.
const VERSION_SAMPLES: usize = 8;

/// The streaming buffer: what the encoder holds before writing and the decoder before parsing.
const STREAM_BUFFER: usize = 1 << 20;

/// Why a payload could not be decoded. Every arm names the byte offset where it was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    Truncated {
        at: usize,
        wanted: usize,
    },
    UnknownTag {
        at: usize,
        tag: u8,
        decoding: &'static str,
    },
    VarintOverlong {
        at: usize,
    },
    BackReferenceUnassigned {
        at: usize,
        id: u64,
        assigned: usize,
    },
    BackReferenceCyclic {
        at: usize,
        id: u64,
    },
    BackReferenceTypeMismatch {
        at: usize,
        id: u64,
        expected: &'static str,
    },
    InvalidUtf8 {
        at: usize,
    },
    InvalidChar {
        at: usize,
        value: u32,
    },
    LengthExceedsInput {
        at: usize,
        length: u64,
        remaining: usize,
    },
    IntegerOutOfRange {
        at: usize,
        decoding: &'static str,
    },
    TrailingBytes {
        at: usize,
        remaining: usize,
    },
    /// A version written as a difference does not apply to the version it names: it removes a key
    /// that version does not hold, or the result is not the declared length.
    DifferenceInconsistent {
        at: usize,
        id: u64,
    },
    /// The input could not be read.
    Read {
        at: usize,
        cause: String,
    },
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::Truncated { at, wanted } => {
                write!(f, "truncated at byte {at}: {wanted} more byte(s) needed")
            }
            DecodeError::UnknownTag { at, tag, decoding } => {
                write!(
                    f,
                    "unknown tag {tag} at byte {at} while decoding {decoding}"
                )
            }
            DecodeError::VarintOverlong { at } => write!(f, "overlong varint at byte {at}"),
            DecodeError::BackReferenceUnassigned { at, id, assigned } => write!(
                f,
                "back-reference at byte {at} names id {id}, but only {assigned} id(s) are assigned"
            ),
            DecodeError::BackReferenceCyclic { at, id } => write!(
                f,
                "back-reference at byte {at} names id {id}, whose value is still being decoded"
            ),
            DecodeError::BackReferenceTypeMismatch { at, id, expected } => write!(
                f,
                "back-reference at byte {at} names id {id}, which is not a {expected}"
            ),
            DecodeError::InvalidUtf8 { at } => {
                write!(f, "invalid UTF-8 in the string at byte {at}")
            }
            DecodeError::InvalidChar { at, value } => {
                write!(f, "{value:#x} at byte {at} is not a Unicode scalar value")
            }
            DecodeError::LengthExceedsInput {
                at,
                length,
                remaining,
            } => write!(
                f,
                "length {length} at byte {at} exceeds the {remaining} byte(s) remaining"
            ),
            DecodeError::IntegerOutOfRange { at, decoding } => {
                write!(f, "integer at byte {at} is out of range for {decoding}")
            }
            DecodeError::DifferenceInconsistent { at, id } => write!(
                f,
                "the difference at byte {at} does not apply to the version with id {id}"
            ),
            DecodeError::Read { at, cause } => write!(f, "reading byte {at}: {cause}"),
            DecodeError::TrailingBytes { at, remaining } => {
                write!(
                    f,
                    "{remaining} byte(s) left over after the root value, from byte {at}"
                )
            }
        }
    }
}

impl std::error::Error for DecodeError {}

/// A collection already written, held so its root stays the one its address names. One allocation
/// per collection, shared by its root entry and every version sample that names it.
type HeldRoot = (Rc<dyn Any>, u64);

/// The encoding side: the output (in memory, or a bounded buffer drained into a sink and hashed as
/// it goes), the table of shared allocations already written, and the collections already written.
///
/// THE TABLES ARE THE ENCODER'S WHOLE WORKING SET, and they are sized by what can be named again --
/// one entry per shared allocation and per collection root -- never by the payload, which streams
/// out. They are ordered maps rather than hash tables for their growth: a hash table grows by
/// allocating twice its array while the old one is still live, a transient as large as the table,
/// in one contiguous block the allocator serves from fresh memory; an ordered map grows one small
/// node at a time, from memory the resolve before the commit has already released. An address names
/// one live allocation for the whole encoding (the root is borrowed throughout), so the address is
/// the key; a type mismatch is still refused, by the decoder's downcast.
pub struct Encoder {
    out: Vec<u8>,
    sink: Option<Box<dyn std::io::Write>>,
    digest: Sha256,
    written: u64,
    sink_error: Option<std::io::Error>,
    /// Shared allocations already written, by address: an `Rc` with more than one strong owner.
    seen: BTreeMap<usize, u64>,
    /// Collections by length, first-entry address and id: a later handle on one of these roots is a
    /// back-reference.
    roots: BTreeMap<(usize, usize, u64), Rc<dyn Any>>,
    /// The latest collection written whose entries include the one at this address: the version a
    /// later one is written as a difference from.
    versions: BTreeMap<usize, HeldRoot>,
    next_id: u64,
}

impl Encoder {
    fn new() -> Self {
        Encoder {
            out: Vec::new(),
            sink: None,
            digest: Sha256::new(),
            written: 0,
            sink_error: None,
            seen: BTreeMap::new(),
            roots: BTreeMap::new(),
            versions: BTreeMap::new(),
            next_id: 0,
        }
    }

    fn streaming(sink: Box<dyn std::io::Write>) -> Self {
        Encoder {
            out: Vec::with_capacity(STREAM_BUFFER),
            sink: Some(sink),
            ..Encoder::new()
        }
    }

    /// Hand the buffered bytes to the sink, hashing them. After a write error nothing more is
    /// written; the error is reported when the encoding finishes.
    fn drain(&mut self) {
        let Some(sink) = self.sink.as_mut() else {
            return;
        };
        if self.sink_error.is_none() {
            self.digest.update(&self.out);
            self.written += self.out.len() as u64;
            if let Err(e) = sink.write_all(&self.out) {
                self.sink_error = Some(e);
            }
        }
        self.out.clear();
    }

    fn drain_when_full(&mut self) {
        if self.sink.is_some() && self.out.len() >= STREAM_BUFFER {
            self.drain();
        }
    }

    pub fn byte(&mut self, b: u8) {
        self.out.push(b);
        self.drain_when_full();
    }

    pub fn bytes(&mut self, b: &[u8]) {
        self.out.extend_from_slice(b);
        self.drain_when_full();
    }

    pub fn varint(&mut self, mut v: u64) {
        loop {
            let low = (v & 0x7f) as u8;
            v >>= 7;
            if v == 0 {
                self.out.push(low);
                break;
            }
            self.out.push(low | 0x80);
        }
        self.drain_when_full();
    }

    pub fn length(&mut self, n: usize) {
        self.varint(n as u64);
    }
}

/// The decoding side: the input (read through a bounded buffer, and hashed as it is read when the
/// payload is enveloped), the read position, and the values that can be referenced again. A slot is
/// `None` while its value is still being decoded, so a back-reference into it is a cycle.
pub struct Decoder<'a> {
    source: &'a mut dyn std::io::Read,
    /// The payload's length: the decoder reads exactly this many bytes and no more.
    length: usize,
    buffer: Vec<u8>,
    /// The unread part of `buffer` is `buffer[next..]`.
    next: usize,
    /// Bytes read from `source` so far.
    fetched: usize,
    pos: usize,
    digest: Option<Sha256>,
    table: Vec<Option<Rc<dyn Any>>>,
}

impl<'a> Decoder<'a> {
    fn new(source: &'a mut dyn std::io::Read, length: usize, digest: Option<Sha256>) -> Self {
        Decoder {
            source,
            length,
            buffer: Vec::new(),
            next: 0,
            fetched: 0,
            pos: 0,
            digest,
            table: Vec::new(),
        }
    }

    pub fn position(&self) -> usize {
        self.pos
    }

    pub fn remaining(&self) -> usize {
        self.length - self.pos
    }

    /// Replace the consumed buffer with the next bytes of the payload. `Ok(false)` at its end.
    fn refill(&mut self) -> Result<bool, DecodeError> {
        let want = (self.length - self.fetched).min(STREAM_BUFFER);
        if want == 0 {
            return Ok(false);
        }
        self.buffer.resize(want, 0);
        self.source
            .read_exact(&mut self.buffer)
            .map_err(|e| DecodeError::Read {
                at: self.fetched,
                cause: e.to_string(),
            })?;
        if let Some(d) = self.digest.as_mut() {
            d.update(&self.buffer);
        }
        self.fetched += want;
        self.next = 0;
        Ok(true)
    }

    pub fn byte(&mut self) -> Result<u8, DecodeError> {
        if self.next == self.buffer.len() && !self.refill()? {
            return Err(DecodeError::Truncated {
                at: self.pos,
                wanted: 1,
            });
        }
        let b = self.buffer[self.next];
        self.next += 1;
        self.pos += 1;
        Ok(b)
    }

    pub fn bytes(&mut self, n: usize) -> Result<Vec<u8>, DecodeError> {
        if self.remaining() < n {
            return Err(DecodeError::Truncated {
                at: self.pos,
                wanted: n - self.remaining(),
            });
        }
        let mut out = Vec::with_capacity(n);
        while out.len() < n {
            if self.next == self.buffer.len() {
                self.refill()?;
            }
            let take = (n - out.len()).min(self.buffer.len() - self.next);
            out.extend_from_slice(&self.buffer[self.next..self.next + take]);
            self.next += take;
            self.pos += take;
        }
        Ok(out)
    }

    /// Read and hash the rest of the payload without decoding it, so a refused decode can still be
    /// told apart: a corrupt file (the digest fails) from a codec defect (the digest holds).
    fn drain(&mut self) -> Result<(), DecodeError> {
        self.pos = self.fetched;
        self.next = self.buffer.len();
        while self.refill()? {
            self.pos = self.fetched;
            self.next = self.buffer.len();
        }
        Ok(())
    }

    pub fn varint(&mut self) -> Result<u64, DecodeError> {
        let at = self.pos;
        let mut v: u64 = 0;
        for shift in (0..64).step_by(7) {
            let b = self.byte()?;
            let low = u64::from(b & 0x7f);
            if shift == 63 && low > 1 {
                return Err(DecodeError::VarintOverlong { at });
            }
            v |= low << shift;
            if b & 0x80 == 0 {
                return Ok(v);
            }
        }
        Err(DecodeError::VarintOverlong { at })
    }

    /// A collection length, refused when it exceeds the remaining input (every element writes at
    /// least one byte), so a corrupt length never drives an allocation or a loop past the input.
    pub fn length(&mut self) -> Result<usize, DecodeError> {
        let at = self.pos;
        let n = self.varint()?;
        if n > self.remaining() as u64 {
            return Err(DecodeError::LengthExceedsInput {
                at,
                length: n,
                remaining: self.remaining(),
            });
        }
        Ok(n as usize)
    }

    /// A count that is not bounded by the bytes left -- a declared result size, checked against what
    /// was built rather than used to allocate.
    fn length_unbounded(&mut self) -> Result<usize, DecodeError> {
        let at = self.pos;
        let n = self.varint()?;
        usize::try_from(n).map_err(|_| DecodeError::IntegerOutOfRange {
            at,
            decoding: "usize",
        })
    }

    pub fn tag(&mut self, limit: u8, decoding: &'static str) -> Result<u8, DecodeError> {
        let at = self.pos;
        let t = self.byte()?;
        if t >= limit {
            return Err(DecodeError::UnknownTag {
                at,
                tag: t,
                decoding,
            });
        }
        Ok(t)
    }
}

/// A type the resolved program is made of. `encode` must write at least one byte (module header).
pub trait SharedCodec: Sized {
    fn encode(&self, enc: &mut Encoder);
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError>;
    /// Whether `other` is this very value as the codec keeps it: the same allocation for an `Rc`,
    /// the same root for a persistent collection, an equal scalar or string. `false` when the codec
    /// cannot tell cheaply, which only writes a version's entry again -- never wrong, only less
    /// compact.
    fn is_same(&self, _other: &Self) -> bool {
        false
    }
}

/// Encode a root value. Sharing is tracked across the whole root, so an allocation reached twice
/// anywhere under it is written once.
pub fn encode_root<T: SharedCodec>(root: &T) -> Vec<u8> {
    let mut enc = Encoder::new();
    root.encode(&mut enc);
    enc.out
}

/// Decode a root value that must consume the whole input.
pub fn decode_root<T: SharedCodec>(bytes: &[u8]) -> Result<T, DecodeError> {
    let mut source = bytes;
    let mut dec = Decoder::new(&mut source, bytes.len(), None);
    decode_whole(&mut dec)
}

fn decode_whole<T: SharedCodec>(dec: &mut Decoder<'_>) -> Result<T, DecodeError> {
    let v = T::decode(dec)?;
    if dec.remaining() != 0 {
        return Err(DecodeError::TrailingBytes {
            at: dec.pos,
            remaining: dec.remaining(),
        });
    }
    Ok(v)
}

impl<T: SharedCodec + 'static> SharedCodec for Rc<T> {
    fn is_same(&self, other: &Self) -> bool {
        Rc::ptr_eq(self, other)
    }
    fn encode(&self, enc: &mut Encoder) {
        if Rc::strong_count(self) == 1 {
            enc.byte(RC_UNIQUE);
            stacker::maybe_grow(256 * 1024, 8 * 1024 * 1024, || (**self).encode(enc));
            return;
        }
        let key = Rc::as_ptr(self) as *const () as usize;
        if let Some(id) = enc.seen.get(&key) {
            let id = *id;
            enc.byte(RC_BACK);
            enc.varint(id);
            return;
        }
        let id = enc.next_id;
        enc.next_id += 1;
        enc.seen.insert(key, id);
        enc.byte(RC_NEW);
        stacker::maybe_grow(256 * 1024, 8 * 1024 * 1024, || (**self).encode(enc));
    }

    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        let at = dec.pos;
        match dec.tag(3, "Rc")? {
            RC_UNIQUE => Ok(Rc::new(stacker::maybe_grow(
                256 * 1024,
                8 * 1024 * 1024,
                || T::decode(dec),
            )?)),
            RC_NEW => {
                let slot = dec.table.len();
                dec.table.push(None);
                let value = stacker::maybe_grow(256 * 1024, 8 * 1024 * 1024, || T::decode(dec))?;
                let rc = Rc::new(value);
                dec.table[slot] = Some(rc.clone() as Rc<dyn Any>);
                Ok(rc)
            }
            _ => {
                let id = dec.varint()?;
                let assigned = dec.table.len();
                match usize::try_from(id).ok().and_then(|i| dec.table.get(i)) {
                    None => Err(DecodeError::BackReferenceUnassigned { at, id, assigned }),
                    Some(None) => Err(DecodeError::BackReferenceCyclic { at, id }),
                    Some(Some(any)) => any.clone().downcast::<T>().map_err(|_| {
                        DecodeError::BackReferenceTypeMismatch {
                            at,
                            id,
                            expected: std::any::type_name::<T>(),
                        }
                    }),
                }
            }
        }
    }
}

impl<T: SharedCodec> SharedCodec for Box<T> {
    fn is_same(&self, other: &Self) -> bool {
        (**self).is_same(other)
    }
    fn encode(&self, enc: &mut Encoder) {
        (**self).encode(enc)
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(Box::new(T::decode(dec)?))
    }
}

impl SharedCodec for () {
    fn encode(&self, enc: &mut Encoder) {
        enc.byte(0);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        dec.tag(1, "()")?;
        Ok(())
    }
}

impl SharedCodec for bool {
    fn is_same(&self, other: &Self) -> bool {
        self == other
    }
    fn encode(&self, enc: &mut Encoder) {
        enc.byte(u8::from(*self));
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(dec.tag(2, "bool")? == 1)
    }
}

macro_rules! unsigned_codec {
    ($($t:ty),*) => {$(
        impl SharedCodec for $t {
            fn is_same(&self, other: &Self) -> bool {
                self == other
            }
            fn encode(&self, enc: &mut Encoder) {
                enc.varint(*self as u64);
            }
            fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
                let at = dec.position();
                let v = dec.varint()?;
                <$t>::try_from(v).map_err(|_| DecodeError::IntegerOutOfRange { at, decoding: stringify!($t) })
            }
        }
    )*};
}
unsigned_codec!(u8, u16, u32, u64, usize);

macro_rules! signed_codec {
    ($($t:ty),*) => {$(
        impl SharedCodec for $t {
            fn is_same(&self, other: &Self) -> bool {
                self == other
            }
            fn encode(&self, enc: &mut Encoder) {
                let v = *self as i64;
                enc.varint(((v << 1) ^ (v >> 63)) as u64);
            }
            fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
                let at = dec.position();
                let z = dec.varint()?;
                let v = ((z >> 1) as i64) ^ -((z & 1) as i64);
                <$t>::try_from(v).map_err(|_| DecodeError::IntegerOutOfRange { at, decoding: stringify!($t) })
            }
        }
    )*};
}
signed_codec!(i8, i16, i32, i64, isize);

impl SharedCodec for f64 {
    fn encode(&self, enc: &mut Encoder) {
        enc.bytes(&self.to_bits().to_le_bytes());
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        let b = dec.bytes(8)?;
        let mut a = [0u8; 8];
        a.copy_from_slice(&b);
        Ok(f64::from_bits(u64::from_le_bytes(a)))
    }
}

impl SharedCodec for char {
    fn is_same(&self, other: &Self) -> bool {
        self == other
    }
    fn encode(&self, enc: &mut Encoder) {
        enc.varint(u64::from(u32::from(*self)));
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        let at = dec.position();
        let v = dec.varint()?;
        let u = u32::try_from(v).map_err(|_| DecodeError::IntegerOutOfRange {
            at,
            decoding: "char",
        })?;
        char::from_u32(u).ok_or(DecodeError::InvalidChar { at, value: u })
    }
}

impl SharedCodec for String {
    fn is_same(&self, other: &Self) -> bool {
        self == other
    }
    fn encode(&self, enc: &mut Encoder) {
        enc.length(self.len());
        enc.bytes(self.as_bytes());
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        let n = dec.length()?;
        let at = dec.position();
        let b = dec.bytes(n)?;
        String::from_utf8(b).map_err(|_| DecodeError::InvalidUtf8 { at })
    }
}

impl<T: SharedCodec> SharedCodec for Option<T> {
    fn is_same(&self, other: &Self) -> bool {
        match (self, other) {
            (None, None) => true,
            (Some(a), Some(b)) => a.is_same(b),
            _ => false,
        }
    }
    fn encode(&self, enc: &mut Encoder) {
        match self {
            None => enc.byte(0),
            Some(v) => {
                enc.byte(1);
                v.encode(enc);
            }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(2, "Option")? {
            0 => Ok(None),
            _ => Ok(Some(T::decode(dec)?)),
        }
    }
}

impl<T: SharedCodec> SharedCodec for Vec<T> {
    fn encode(&self, enc: &mut Encoder) {
        enc.length(self.len());
        self.iter().for_each(|v| v.encode(enc));
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        let n = dec.length()?;
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            out.push(T::decode(dec)?);
        }
        Ok(out)
    }
}

/// What the codec needs of a persistent collection to keep its sharing: its first entry's address
/// (the cheap way to find an earlier handle on its root), the addresses of entries spread across it
/// (the way to find an earlier version it shares nodes with), its length, whether another handle is
/// on the same root, and whether it has a heap root at all.
trait SharedRoot: Clone + 'static {
    fn first_address(&self) -> Option<usize>;
    /// Entry addresses spread across the collection. A version and its predecessor share every node
    /// the update did not copy, so they share most of these; the first entry alone misses whenever
    /// the update copied its node.
    fn sample_addresses(&self) -> Vec<usize> {
        self.first_address().into_iter().collect()
    }
    fn length(&self) -> usize;
    fn same_root(&self, other: &Self) -> bool;
    fn has_root(&self) -> bool {
        true
    }
    /// The difference from an earlier version, when it is smaller than the collection: written by
    /// `encode_difference`. `None` writes the collection whole.
    fn difference_from<'s>(&'s self, _base: &'s Self) -> Option<DifferenceWriter<'s>> {
        None
    }
}

type DifferenceWriter<'s> = Box<dyn FnOnce(&mut Encoder) + 's>;

fn address_of<T>(r: &T) -> usize {
    r as *const T as usize
}

/// Write a collection: empty; flat (no heap root another handle could share); a back-reference to
/// an earlier handle on its root; a difference from an earlier version; or whole. A collection
/// written whole or as a difference takes the next id. It is offered to later handles only once
/// its own body is written, so nothing inside it can name it.
fn encode_shared_root<C: SharedRoot>(c: &C, enc: &mut Encoder, whole: impl FnOnce(&mut Encoder)) {
    let Some(address) = c.first_address() else {
        enc.byte(COLL_EMPTY);
        return;
    };
    if !c.has_root() {
        enc.byte(COLL_FLAT);
        whole(enc);
        return;
    }
    let length = c.length();
    let held = enc
        .roots
        .range((length, address, 0)..=(length, address, u64::MAX))
        .find(|(_, h)| h.downcast_ref::<C>().is_some_and(|h| h.same_root(c)))
        .map(|((_, _, id), _)| *id);
    if let Some(id) = held {
        enc.byte(COLL_BACK);
        enc.varint(id);
        return;
    }
    let samples = c.sample_addresses();
    let id = enc.next_id;
    enc.next_id += 1;
    let base: Option<(C, u64)> = samples.iter().find_map(|sample| {
        enc.versions
            .get(sample)
            .and_then(|(h, base_id)| h.downcast_ref::<C>().map(|b| (b.clone(), *base_id)))
    });
    let difference = base
        .as_ref()
        .and_then(|(b, base_id)| c.difference_from(b).map(|write| (write, *base_id)));
    match difference {
        Some((write, base_id)) => {
            enc.byte(COLL_DIFF);
            enc.varint(base_id);
            enc.length(length);
            stacker::maybe_grow(256 * 1024, 8 * 1024 * 1024, || write(enc));
        }
        None => {
            enc.byte(COLL_NEW);
            stacker::maybe_grow(256 * 1024, 8 * 1024 * 1024, || whole(enc));
        }
    }
    let held: Rc<dyn Any> = Rc::new(c.clone());
    enc.roots.insert((length, address, id), held.clone());
    for sample in samples {
        enc.versions.insert(sample, (held.clone(), id));
    }
}

/// The value a back-reference or a difference names: decoded, finished, and of this type.
fn referenced<C: SharedRoot>(dec: &Decoder<'_>, at: usize, id: u64) -> Result<C, DecodeError> {
    let assigned = dec.table.len();
    match usize::try_from(id).ok().and_then(|i| dec.table.get(i)) {
        None => Err(DecodeError::BackReferenceUnassigned { at, id, assigned }),
        Some(None) => Err(DecodeError::BackReferenceCyclic { at, id }),
        Some(Some(any)) => any.downcast_ref::<C>().cloned().ok_or(
            DecodeError::BackReferenceTypeMismatch {
                at,
                id,
                expected: std::any::type_name::<C>(),
            },
        ),
    }
}

/// Read a collection written by `encode_shared_root`. `apply` reads a difference and applies it to
/// the named version's clone.
fn decode_shared_root<C: SharedRoot>(
    dec: &mut Decoder<'_>,
    empty: impl FnOnce() -> C,
    whole: impl FnOnce(&mut Decoder<'_>) -> Result<C, DecodeError>,
    apply: impl FnOnce(&mut Decoder<'_>, C, u64) -> Result<C, DecodeError>,
) -> Result<C, DecodeError> {
    let at = dec.pos;
    match dec.tag(5, std::any::type_name::<C>())? {
        COLL_EMPTY => Ok(empty()),
        COLL_FLAT => whole(dec),
        COLL_BACK => {
            let id = dec.varint()?;
            referenced(dec, at, id)
        }
        tag => {
            let slot = dec.table.len();
            dec.table.push(None);
            let value = if tag == COLL_NEW {
                stacker::maybe_grow(256 * 1024, 8 * 1024 * 1024, || whole(dec))?
            } else {
                let id = dec.varint()?;
                let base: C = referenced(dec, at, id)?;
                let length = dec.length_unbounded()?;
                let value =
                    stacker::maybe_grow(256 * 1024, 8 * 1024 * 1024, || apply(dec, base, id))?;
                if value.length() != length {
                    return Err(DecodeError::DifferenceInconsistent { at, id });
                }
                value
            };
            dec.table[slot] = Some(Rc::new(value.clone()) as Rc<dyn Any>);
            Ok(value)
        }
    }
}

/// A difference cannot be applied by a type that never writes one.
fn no_difference<C>(dec: &mut Decoder<'_>, _base: C, _id: u64) -> Result<C, DecodeError> {
    Err(DecodeError::UnknownTag {
        at: dec.pos,
        tag: COLL_DIFF,
        decoding: std::any::type_name::<C>(),
    })
}

impl<T: Clone + 'static> SharedRoot for im::Vector<T> {
    fn first_address(&self) -> Option<usize> {
        self.head().map(address_of)
    }
    fn length(&self) -> usize {
        self.len()
    }
    fn same_root(&self, other: &Self) -> bool {
        self.ptr_eq(other)
    }
    fn has_root(&self) -> bool {
        !self.is_inline()
    }
}

impl<T: SharedCodec + Clone + 'static> SharedCodec for im::Vector<T> {
    fn is_same(&self, other: &Self) -> bool {
        self.same_root(other)
    }
    fn encode(&self, enc: &mut Encoder) {
        encode_shared_root(self, enc, |enc| {
            enc.length(self.len());
            self.iter().for_each(|v| v.encode(enc));
        })
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        decode_shared_root(
            dec,
            im::Vector::new,
            |dec| {
                let n = dec.length()?;
                let mut out = im::Vector::new();
                for _ in 0..n {
                    out.push_back(T::decode(dec)?);
                }
                Ok(out)
            },
            no_difference,
        )
    }
}

impl<T: Ord + Clone + 'static> SharedRoot for im::OrdSet<T> {
    fn first_address(&self) -> Option<usize> {
        self.iter().next().map(address_of)
    }
    fn length(&self) -> usize {
        self.len()
    }
    fn same_root(&self, other: &Self) -> bool {
        self.ptr_eq(other)
    }
}

impl<T: SharedCodec + Ord + Clone + 'static> SharedCodec for im::OrdSet<T> {
    fn is_same(&self, other: &Self) -> bool {
        self.same_root(other)
    }
    fn encode(&self, enc: &mut Encoder) {
        encode_shared_root(self, enc, |enc| {
            enc.length(self.len());
            self.iter().for_each(|v| v.encode(enc));
        })
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        decode_shared_root(
            dec,
            im::OrdSet::new,
            |dec| {
                let n = dec.length()?;
                let mut out = im::OrdSet::new();
                for _ in 0..n {
                    out.insert(T::decode(dec)?);
                }
                Ok(out)
            },
            no_difference,
        )
    }
}

impl<K: Ord + Clone + 'static, V: Clone + 'static> SharedRoot for im::OrdMap<K, V> {
    fn first_address(&self) -> Option<usize> {
        self.iter().next().map(|(k, _)| address_of(k))
    }
    fn length(&self) -> usize {
        self.len()
    }
    fn same_root(&self, other: &Self) -> bool {
        self.ptr_eq(other)
    }
}

impl<K, V> SharedCodec for im::OrdMap<K, V>
where
    K: SharedCodec + Ord + Clone + 'static,
    V: SharedCodec + Clone + 'static,
{
    fn is_same(&self, other: &Self) -> bool {
        self.same_root(other)
    }
    fn encode(&self, enc: &mut Encoder) {
        encode_shared_root(self, enc, |enc| {
            enc.length(self.len());
            self.iter().for_each(|(k, v)| {
                k.encode(enc);
                v.encode(enc);
            });
        })
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        decode_shared_root(
            dec,
            im::OrdMap::new,
            |dec| {
                let n = dec.length()?;
                let mut out = im::OrdMap::new();
                for _ in 0..n {
                    let k = K::decode(dec)?;
                    out.insert(k, V::decode(dec)?);
                }
                Ok(out)
            },
            no_difference,
        )
    }
}

impl<K, V, S> SharedRoot for im::HashMap<K, V, S>
where
    K: SharedCodec + Hash + Eq + Clone + 'static,
    V: SharedCodec + Clone + 'static,
    S: BuildHasher + 'static,
{
    fn first_address(&self) -> Option<usize> {
        self.iter().next().map(|(k, _)| address_of(k))
    }
    fn sample_addresses(&self) -> Vec<usize> {
        let step = (self.len() / VERSION_SAMPLES).max(1);
        self.iter()
            .step_by(step)
            .take(VERSION_SAMPLES)
            .map(|(k, _)| address_of(k))
            .collect()
    }
    fn length(&self) -> usize {
        self.len()
    }
    fn same_root(&self, other: &Self) -> bool {
        self.ptr_eq(other)
    }
    /// The entries the base does not hold as this very entry, and the base's keys this version does
    /// not hold. An entry in a node the update copied is a copy at another address, so it counts as
    /// unchanged when the base holds the same value under its key (`is_same`); writing it again
    /// would make the decoder copy that node a second time for nothing. Written only when smaller
    /// than the version itself.
    fn difference_from<'s>(&'s self, base: &'s Self) -> Option<DifferenceWriter<'s>> {
        let limit = self.len() / 2;
        let mut changed: Vec<(&K, &V)> = Vec::new();
        for (k, v) in self.iter() {
            let unchanged = base
                .get_key_value(k)
                .is_some_and(|(held, held_value)| std::ptr::eq(held, k) || held_value.is_same(v));
            if !unchanged {
                changed.push((k, v));
                if changed.len() > limit {
                    return None;
                }
            }
        }
        let removed: Vec<&K> = base
            .keys()
            .filter(|k| !self.contains_key(*k))
            .collect();
        if (changed.len() + removed.len()) * 2 > self.len() {
            return None;
        }
        Some(Box::new(move |enc: &mut Encoder| {
            enc.length(removed.len());
            removed.iter().for_each(|k| k.encode(enc));
            enc.length(changed.len());
            changed.iter().for_each(|(k, v)| {
                k.encode(enc);
                v.encode(enc);
            });
        }))
    }
}

impl<K, V, S> SharedCodec for im::HashMap<K, V, S>
where
    K: SharedCodec + Hash + Eq + Clone + 'static,
    V: SharedCodec + Clone + 'static,
    S: BuildHasher + Default + 'static,
{
    fn is_same(&self, other: &Self) -> bool {
        self.same_root(other)
    }
    fn encode(&self, enc: &mut Encoder) {
        encode_shared_root(self, enc, |enc| {
            enc.length(self.len());
            self.iter().for_each(|(k, v)| {
                k.encode(enc);
                v.encode(enc);
            });
        })
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        decode_shared_root(
            dec,
            || im::HashMap::with_hasher(S::default()),
            |dec| {
                let n = dec.length()?;
                let mut out = im::HashMap::with_hasher(S::default());
                for _ in 0..n {
                    let k = K::decode(dec)?;
                    out.insert(k, V::decode(dec)?);
                }
                Ok(out)
            },
            |dec, mut out, id| {
                let at = dec.pos;
                let removed = dec.length()?;
                for _ in 0..removed {
                    let k = K::decode(dec)?;
                    if out.remove(&k).is_none() {
                        return Err(DecodeError::DifferenceInconsistent { at, id });
                    }
                }
                let changed = dec.length()?;
                for _ in 0..changed {
                    let k = K::decode(dec)?;
                    out.insert(k, V::decode(dec)?);
                }
                Ok(out)
            },
        )
    }
}

impl<K, S> SharedRoot for im::HashSet<K, S>
where
    K: Hash + Eq + Clone + 'static,
    S: BuildHasher + 'static,
{
    fn first_address(&self) -> Option<usize> {
        self.iter().next().map(address_of)
    }
    fn length(&self) -> usize {
        self.len()
    }
    fn same_root(&self, other: &Self) -> bool {
        self.ptr_eq(other)
    }
}

impl<K, S> SharedCodec for im::HashSet<K, S>
where
    K: SharedCodec + Hash + Eq + Clone + 'static,
    S: BuildHasher + Default + 'static,
{
    fn is_same(&self, other: &Self) -> bool {
        self.same_root(other)
    }
    fn encode(&self, enc: &mut Encoder) {
        encode_shared_root(self, enc, |enc| {
            enc.length(self.len());
            self.iter().for_each(|k| k.encode(enc));
        })
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        decode_shared_root(
            dec,
            || im::HashSet::with_hasher(S::default()),
            |dec| {
                let n = dec.length()?;
                let mut out = im::HashSet::with_hasher(S::default());
                for _ in 0..n {
                    out.insert(K::decode(dec)?);
                }
                Ok(out)
            },
            no_difference,
        )
    }
}

impl<K, V, S> SharedCodec for HashMap<K, V, S>
where
    K: SharedCodec + Hash + Eq,
    V: SharedCodec,
    S: BuildHasher + Default,
{
    fn encode(&self, enc: &mut Encoder) {
        enc.length(self.len());
        self.iter().for_each(|(k, v)| {
            k.encode(enc);
            v.encode(enc);
        });
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        let n = dec.length()?;
        let mut out = HashMap::with_capacity_and_hasher(n, S::default());
        for _ in 0..n {
            let k = K::decode(dec)?;
            out.insert(k, V::decode(dec)?);
        }
        Ok(out)
    }
}

impl<K: SharedCodec + Ord, V: SharedCodec> SharedCodec for BTreeMap<K, V> {
    fn encode(&self, enc: &mut Encoder) {
        enc.length(self.len());
        self.iter().for_each(|(k, v)| {
            k.encode(enc);
            v.encode(enc);
        });
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        let n = dec.length()?;
        let mut out = BTreeMap::new();
        for _ in 0..n {
            let k = K::decode(dec)?;
            out.insert(k, V::decode(dec)?);
        }
        Ok(out)
    }
}

impl<T: SharedCodec + Ord> SharedCodec for BTreeSet<T> {
    fn encode(&self, enc: &mut Encoder) {
        enc.length(self.len());
        self.iter().for_each(|v| v.encode(enc));
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        let n = dec.length()?;
        let mut out = BTreeSet::new();
        for _ in 0..n {
            out.insert(T::decode(dec)?);
        }
        Ok(out)
    }
}

macro_rules! tuple_codec {
    ($($name:ident),+) => {
        impl<$($name: SharedCodec),+> SharedCodec for ($($name,)+) {
            #[allow(non_snake_case)]
            fn encode(&self, enc: &mut Encoder) {
                let ($($name,)+) = self;
                $($name.encode(enc);)+
            }
            fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
                Ok(($($name::decode(dec)?,)+))
            }
        }
    };
}
tuple_codec!(A, B);
tuple_codec!(A, B, C);
tuple_codec!(A, B, C, D);

// ---------------------------------------------------------------------------------------------
// THE ENVELOPE. A stored payload is `magic | format version | request key | payload length |
// payload | SHA-256(payload)`. `open` checks all of them, in that order, before the payload is
// handed to `decode_root`, so a flipped byte, a short file, a payload stored under another key or
// written by another format version refuses instead of decoding into something plausible.

pub const ENVELOPE_MAGIC: &[u8; 8] = b"GUNBCRP\0";

/// Bumped whenever an encoding in this module or in an implementation for a generated type changes.
/// v4 (from main's v2, two changes in one bump): `CompilerDiagnostic` gained
/// `CallerResourceAdmissionRefused` and `CallerResourceEmissionInvariantBreached` (tags 26, 27),
/// shifting every tag above them by two; `VarBindingKind::FunctionValueBinding` gained
/// `declared: DeclaredCallableIdentity` and `admission: CallAdmissionEvidence` (payload under the
/// existing tag 1), and the variant `UnresolvedValueName` was appended at tag 5. No v2 or v3 bytes
/// are readable under v4, and the envelope refuses them by version. Merge rule: whoever bumps this
/// constant second takes main's value plus one with the note rewritten.
pub const FORMAT_VERSION: u32 = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnvelopeError {
    Truncated { length: usize, needed: usize },
    MagicMismatch,
    VersionMismatch { found: u32, expected: u32 },
    KeyMismatch,
    PayloadLengthMismatch { declared: u64, present: usize },
    DigestMismatch,
}

impl fmt::Display for EnvelopeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EnvelopeError::Truncated { length, needed } => {
                write!(
                    f,
                    "envelope truncated: {length} byte(s), at least {needed} needed"
                )
            }
            EnvelopeError::MagicMismatch => write!(f, "not a resolved-program envelope (magic)"),
            EnvelopeError::VersionMismatch { found, expected } => {
                write!(f, "format version {found}, this compiler reads {expected}")
            }
            EnvelopeError::KeyMismatch => write!(f, "stored under a different request key"),
            EnvelopeError::PayloadLengthMismatch { declared, present } => {
                write!(f, "payload length {declared} declared, {present} present")
            }
            EnvelopeError::DigestMismatch => write!(f, "payload SHA-256 does not match"),
        }
    }
}

impl std::error::Error for EnvelopeError {}


// SHA-256 (FIPS 180-4), self-contained: the codec seals its own envelope and
// the runtime partition crate carries no external hasher. Deterministic pure
// Rust; the store's keying digest lives in the seed-build crate and is not
// this function's consumer.
const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// SHA-256 over a stream: blocks are compressed as they fill, so nothing the size of the message is
/// ever held.
#[derive(Clone)]
struct Sha256 {
    h: [u32; 8],
    block: [u8; 64],
    filled: usize,
    total: u64,
}

impl Sha256 {
    fn new() -> Self {
        Sha256 {
            h: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            block: [0u8; 64],
            filled: 0,
            total: 0,
        }
    }

    fn update(&mut self, mut data: &[u8]) {
        self.total = self.total.wrapping_add(data.len() as u64);
        if self.filled > 0 {
            let take = (64 - self.filled).min(data.len());
            self.block[self.filled..self.filled + take].copy_from_slice(&data[..take]);
            self.filled += take;
            data = &data[take..];
            if self.filled < 64 {
                return;
            }
            let block = self.block;
            self.compress(&block);
            self.filled = 0;
        }
        let mut chunks = data.chunks_exact(64);
        for chunk in &mut chunks {
            self.compress(chunk);
        }
        let rest = chunks.remainder();
        self.block[..rest.len()].copy_from_slice(rest);
        self.filled = rest.len();
    }

    fn finish(mut self) -> [u8; 32] {
        let bit_len = self.total.wrapping_mul(8);
        let mut tail = [0u8; 128];
        tail[..self.filled].copy_from_slice(&self.block[..self.filled]);
        tail[self.filled] = 0x80;
        let end = if self.filled < 56 { 64 } else { 128 };
        tail[end - 8..end].copy_from_slice(&bit_len.to_be_bytes());
        for chunk in tail[..end].chunks_exact(64) {
            self.compress(chunk);
        }
        let mut out = [0u8; 32];
        for (i, word) in self.h.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
        }
        out
    }

    fn compress(&mut self, chunk: &[u8]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let h = &mut self.h;
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA256_K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
}

fn private_sha256(message: &[u8]) -> [u8; 32] {
    let mut d = Sha256::new();
    d.update(message);
    d.finish()
}

const ENVELOPE_HEADER: usize = 8 + 4 + 32 + 8;
const ENVELOPE_TRAILER: usize = 32;

pub fn seal(key: &[u8; 32], payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(ENVELOPE_HEADER + payload.len() + ENVELOPE_TRAILER);
    out.extend_from_slice(ENVELOPE_MAGIC);
    out.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    out.extend_from_slice(key);
    out.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    out.extend_from_slice(payload);
    out.extend_from_slice(&private_sha256(payload));
    out
}

pub fn open<'a>(expected_key: &[u8; 32], sealed: &'a [u8]) -> Result<&'a [u8], EnvelopeError> {
    let needed = ENVELOPE_HEADER + ENVELOPE_TRAILER;
    if sealed.len() < needed {
        return Err(EnvelopeError::Truncated {
            length: sealed.len(),
            needed,
        });
    }
    if &sealed[0..8] != ENVELOPE_MAGIC {
        return Err(EnvelopeError::MagicMismatch);
    }
    let mut v = [0u8; 4];
    v.copy_from_slice(&sealed[8..12]);
    let found = u32::from_le_bytes(v);
    if found != FORMAT_VERSION {
        return Err(EnvelopeError::VersionMismatch {
            found,
            expected: FORMAT_VERSION,
        });
    }
    if &sealed[12..44] != expected_key {
        return Err(EnvelopeError::KeyMismatch);
    }
    let mut l = [0u8; 8];
    l.copy_from_slice(&sealed[44..52]);
    let declared = u64::from_le_bytes(l);
    let present = sealed.len() - needed;
    if declared != present as u64 {
        return Err(EnvelopeError::PayloadLengthMismatch { declared, present });
    }
    let payload = &sealed[ENVELOPE_HEADER..ENVELOPE_HEADER + present];
    if private_sha256(payload).as_slice() != &sealed[ENVELOPE_HEADER + present..] {
        return Err(EnvelopeError::DigestMismatch);
    }
    Ok(payload)
}

/// Why a stored program could not be opened from a reader: its envelope, its payload, or the read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenError {
    Envelope(EnvelopeError),
    Decode(DecodeError),
    Read(String),
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OpenError::Envelope(e) => write!(f, "envelope: {e}"),
            OpenError::Decode(e) => write!(f, "decode: {e}"),
            OpenError::Read(e) => write!(f, "reading: {e}"),
        }
    }
}

impl std::error::Error for OpenError {}

/// Encode `root` and seal it under `key` into `sink`, never holding the payload: the header is
/// written with the payload's length unset, the payload streams through the encoder's bounded
/// buffer and is hashed as it goes, then the length is set and the digest appended. Returns the
/// envelope's size.
pub fn seal_root_to<T: SharedCodec, W: std::io::Write + std::io::Seek + 'static>(
    key: &[u8; 32],
    root: &T,
    mut sink: W,
) -> std::io::Result<(W, u64)> {
    let mut header = Vec::with_capacity(ENVELOPE_HEADER);
    header.extend_from_slice(ENVELOPE_MAGIC);
    header.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    header.extend_from_slice(key);
    header.extend_from_slice(&0u64.to_le_bytes());
    sink.write_all(&header)?;
    let shared = Rc::new(std::cell::RefCell::new(Some(sink)));
    let mut enc = Encoder::streaming(Box::new(SharedSink(shared.clone())));
    root.encode(&mut enc);
    enc.drain();
    if let Some(e) = enc.sink_error.take() {
        return Err(e);
    }
    let (written, digest) = (enc.written, enc.digest.clone().finish());
    drop(enc);
    let mut sink = shared
        .borrow_mut()
        .take()
        .expect("the encoder's sink is returned once it is dropped");
    sink.write_all(&digest)?;
    sink.seek(std::io::SeekFrom::Start(
        (ENVELOPE_MAGIC.len() + 4 + 32) as u64,
    ))?;
    sink.write_all(&written.to_le_bytes())?;
    sink.seek(std::io::SeekFrom::End(0))?;
    Ok((sink, ENVELOPE_HEADER as u64 + written + ENVELOPE_TRAILER as u64))
}

/// The encoder owns its sink as a `Write`; this lends it one the caller takes back afterwards.
struct SharedSink<W>(Rc<std::cell::RefCell<Option<W>>>);

impl<W: std::io::Write> std::io::Write for SharedSink<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self.0.borrow_mut().as_mut() {
            Some(w) => w.write(buf),
            None => Err(std::io::Error::other("the sink was taken back")),
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        match self.0.borrow_mut().as_mut() {
            Some(w) => w.flush(),
            None => Ok(()),
        }
    }
}

/// Open an envelope of `size` bytes from `source` and decode its payload, never holding the payload:
/// the header is checked first (magic, version, key, and the declared length against `size`), then
/// the payload is decoded through a bounded buffer and hashed as it is read, then the digest is
/// compared. A payload whose decode refuses is still read to its end and hashed, so a corrupt file
/// is reported as a digest mismatch and a payload that hashes correctly but will not decode -- a
/// codec defect, not damage -- as the decode refusal it is.
pub fn open_root_from<T: SharedCodec>(
    expected_key: &[u8; 32],
    source: &mut dyn std::io::Read,
    size: u64,
) -> Result<T, OpenError> {
    let needed = ENVELOPE_HEADER + ENVELOPE_TRAILER;
    if size < needed as u64 {
        return Err(OpenError::Envelope(EnvelopeError::Truncated {
            length: size as usize,
            needed,
        }));
    }
    let mut header = [0u8; ENVELOPE_HEADER];
    source
        .read_exact(&mut header)
        .map_err(|e| OpenError::Read(e.to_string()))?;
    if &header[0..8] != ENVELOPE_MAGIC {
        return Err(OpenError::Envelope(EnvelopeError::MagicMismatch));
    }
    let mut v = [0u8; 4];
    v.copy_from_slice(&header[8..12]);
    let found = u32::from_le_bytes(v);
    if found != FORMAT_VERSION {
        return Err(OpenError::Envelope(EnvelopeError::VersionMismatch {
            found,
            expected: FORMAT_VERSION,
        }));
    }
    if &header[12..44] != expected_key {
        return Err(OpenError::Envelope(EnvelopeError::KeyMismatch));
    }
    let mut l = [0u8; 8];
    l.copy_from_slice(&header[44..52]);
    let declared = u64::from_le_bytes(l);
    let present = size - needed as u64;
    if declared != present {
        return Err(OpenError::Envelope(EnvelopeError::PayloadLengthMismatch {
            declared,
            present: present as usize,
        }));
    }
    let length = usize::try_from(declared).map_err(|_| {
        OpenError::Envelope(EnvelopeError::PayloadLengthMismatch {
            declared,
            present: present as usize,
        })
    })?;
    let mut dec = Decoder::new(source, length, Some(Sha256::new()));
    let decoded = decode_whole::<T>(&mut dec);
    if decoded.is_err() {
        dec.drain().map_err(OpenError::Decode)?;
    }
    let digest = dec
        .digest
        .take()
        .expect("the enveloped decoder hashes")
        .finish();
    let mut trailer = [0u8; ENVELOPE_TRAILER];
    dec.source
        .read_exact(&mut trailer)
        .map_err(|e| OpenError::Read(e.to_string()))?;
    if digest != trailer {
        return Err(OpenError::Envelope(EnvelopeError::DigestMismatch));
    }
    decoded.map_err(OpenError::Decode)
}

#[cfg(test)]
mod tests {
    use super::*;

    // A hand-built graph shape with the property the resolved program has: nodes reachable by
    // more than one path, through `Rc`, inside `im::Vector`.
    #[derive(Debug, Clone, PartialEq)]
    struct Node {
        label: String,
        kids: im::Vector<Rc<Node>>,
    }

    impl SharedCodec for Node {
        fn encode(&self, enc: &mut Encoder) {
            self.label.encode(enc);
            self.kids.encode(enc);
        }
        fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
            Ok(Node {
                label: String::decode(dec)?,
                kids: im::Vector::decode(dec)?,
            })
        }
    }

    // A type that can point at itself, to express a cycle in crafted input.
    #[derive(Debug)]
    struct Link(Option<Rc<Link>>);

    impl SharedCodec for Link {
        fn encode(&self, enc: &mut Encoder) {
            self.0.encode(enc)
        }
        fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
            Ok(Link(Option::decode(dec)?))
        }
    }

    fn leaf(label: &str) -> Rc<Node> {
        Rc::new(Node {
            label: label.to_string(),
            kids: im::Vector::new(),
        })
    }

    fn diamond() -> Rc<Node> {
        let shared = leaf("shared");
        let left = Rc::new(Node {
            label: "left".into(),
            kids: im::vector![shared.clone()],
        });
        let right = Rc::new(Node {
            label: "right".into(),
            kids: im::vector![shared],
        });
        Rc::new(Node {
            label: "root".into(),
            kids: im::vector![left, right],
        })
    }

    #[test]
    fn shared_allocation_decodes_as_one_allocation() {
        let decoded: Rc<Node> = decode_root(&encode_root(&diamond())).expect("round trip");
        let via_left = &decoded.kids[0].kids[0];
        let via_right = &decoded.kids[1].kids[0];
        assert!(
            Rc::ptr_eq(via_left, via_right),
            "the leaf reached by two paths must stay one Rc"
        );
        assert_eq!(*decoded, *diamond());
    }

    #[test]
    fn equal_but_separate_allocations_stay_separate() {
        let root = Rc::new(Node {
            label: "root".into(),
            kids: im::vector![leaf("same"), leaf("same")],
        });
        let decoded: Rc<Node> = decode_root(&encode_root(&root)).expect("round trip");
        assert_eq!(decoded.kids[0], decoded.kids[1]);
        assert!(
            !Rc::ptr_eq(&decoded.kids[0], &decoded.kids[1]),
            "sharing must not be invented"
        );
    }

    #[test]
    fn a_shared_value_is_written_once() {
        let big = Rc::new("x".repeat(4096));
        let many: Vec<Rc<String>> = (0..100).map(|_| big.clone()).collect();
        let shared_len = encode_root(&many).len();
        let separate: Vec<Rc<String>> = (0..100).map(|_| Rc::new("x".repeat(4096))).collect();
        let separate_len = encode_root(&separate).len();
        assert!(
            shared_len < 4096 + 1024,
            "shared payload was {shared_len} bytes"
        );
        assert!(
            separate_len > 100 * 4096,
            "separate payload was {separate_len} bytes"
        );
    }

    #[test]
    fn primitives_and_collections_round_trip() {
        let mut hm: im::HashMap<String, i64> = im::HashMap::new();
        hm.insert("a".into(), -5);
        hm.insert("b".into(), i64::MIN);
        let mut om: im::OrdMap<u32, Option<String>> = im::OrdMap::new();
        om.insert(7, None);
        om.insert(u32::MAX, Some("é".into()));
        let mut sm: HashMap<usize, bool> = HashMap::new();
        sm.insert(0, true);
        let value = (
            (hm, om, sm),
            (
                vec![1u8, 255],
                im::vector![-1i32, i32::MAX],
                im::ordset!['a', '\u{10FFFF}'],
            ),
            (1.5f64, String::new(), ()),
            (
                BTreeMap::from([(1u64, Box::new(2i16))]),
                BTreeSet::from([u64::MAX]),
                Some(Some(3usize)),
            ),
        );
        let decoded = decode_root(&encode_root(&value)).expect("round trip");
        assert_eq!(value, decoded);
    }

    #[test]
    fn every_value_writes_at_least_one_byte() {
        assert!(!encode_root(&()).is_empty());
        assert!(!encode_root(&String::new()).is_empty());
        assert!(!encode_root(&Vec::<u8>::new()).is_empty());
        assert!(!encode_root(&im::Vector::<u8>::new()).is_empty());
        assert!(!encode_root(&None::<u8>).is_empty());
        assert!(!encode_root(&0u64).is_empty());
        assert!(!encode_root(&false).is_empty());
    }

    #[test]
    fn truncation_refuses() {
        let bytes = encode_root(&diamond());
        let r: Result<Rc<Node>, _> = decode_root(&bytes[..bytes.len() - 1]);
        assert!(matches!(r, Err(DecodeError::Truncated { .. })), "{r:?}");
    }

    #[test]
    fn trailing_bytes_refuse() {
        let mut bytes = encode_root(&diamond());
        bytes.push(0);
        let r: Result<Rc<Node>, _> = decode_root(&bytes);
        assert!(
            matches!(r, Err(DecodeError::TrailingBytes { remaining: 1, .. })),
            "{r:?}"
        );
    }

    #[test]
    fn unknown_tag_refuses() {
        let r: Result<Rc<String>, _> = decode_root(&[7]);
        assert_eq!(
            r,
            Err(DecodeError::UnknownTag {
                at: 0,
                tag: 7,
                decoding: "Rc"
            })
        );
        let r: Result<Option<u8>, _> = decode_root(&[2]);
        assert!(
            matches!(
                r,
                Err(DecodeError::UnknownTag {
                    decoding: "Option",
                    ..
                })
            ),
            "{r:?}"
        );
    }

    #[test]
    fn back_reference_to_an_unassigned_id_refuses() {
        // A back-reference to id 0 before any allocation was written.
        let r: Result<Rc<String>, _> = decode_root(&[RC_BACK, 0]);
        assert_eq!(
            r,
            Err(DecodeError::BackReferenceUnassigned {
                at: 0,
                id: 0,
                assigned: 0
            })
        );
    }

    #[test]
    fn back_reference_into_an_allocation_being_decoded_refuses_as_a_cycle() {
        // Link(Some(back-reference to the Link being decoded)).
        let r: Result<Rc<Link>, _> = decode_root(&[RC_NEW, 1, RC_BACK, 0]);
        assert!(
            matches!(r, Err(DecodeError::BackReferenceCyclic { id: 0, .. })),
            "{r:?}"
        );
    }

    #[test]
    fn back_reference_to_another_type_refuses() {
        let s = Rc::new("shared".to_string());
        let bytes = encode_root(&(s.clone(), s));
        let r: Result<(Rc<String>, Rc<u64>), _> = decode_root(&bytes);
        assert!(
            matches!(r, Err(DecodeError::BackReferenceTypeMismatch { id: 0, .. })),
            "{r:?}"
        );
    }

    #[test]
    fn a_length_beyond_the_input_refuses_before_allocating() {
        let mut enc = Encoder::new();
        enc.varint(1 << 40);
        let r: Result<Vec<u64>, _> = decode_root(&enc.out);
        assert!(
            matches!(r, Err(DecodeError::LengthExceedsInput { length, .. }) if length == 1 << 40),
            "{r:?}"
        );
    }

    #[test]
    fn invalid_utf8_and_char_refuse() {
        let r: Result<String, _> = decode_root(&[2, 0xff, 0xfe]);
        assert_eq!(r, Err(DecodeError::InvalidUtf8 { at: 1 }));
        let mut enc = Encoder::new();
        enc.varint(0xD800);
        let r: Result<char, _> = decode_root(&enc.out);
        assert_eq!(
            r,
            Err(DecodeError::InvalidChar {
                at: 0,
                value: 0xD800
            })
        );
    }

    #[test]
    fn out_of_range_integer_refuses() {
        let r: Result<u8, _> = decode_root(&encode_root(&256u64));
        assert!(
            matches!(
                r,
                Err(DecodeError::IntegerOutOfRange { decoding: "u8", .. })
            ),
            "{r:?}"
        );
    }

    const KEY: [u8; 32] = [7u8; 32];

    #[test]
    fn sealed_payload_opens_under_its_key() {
        let payload = encode_root(&diamond());
        let sealed = seal(&KEY, &payload);
        assert_eq!(open(&KEY, &sealed), Ok(payload.as_slice()));
    }

    #[test]
    fn a_flipped_payload_byte_refuses() {
        let mut sealed = seal(&KEY, &encode_root(&diamond()));
        sealed[ENVELOPE_HEADER + 3] ^= 0x01;
        assert_eq!(open(&KEY, &sealed), Err(EnvelopeError::DigestMismatch));
    }

    #[test]
    fn a_payload_under_another_key_refuses() {
        let sealed = seal(&KEY, b"payload");
        assert_eq!(open(&[8u8; 32], &sealed), Err(EnvelopeError::KeyMismatch));
    }

    #[test]
    fn another_format_version_refuses() {
        let mut sealed = seal(&KEY, b"payload");
        sealed[8..12].copy_from_slice(&(FORMAT_VERSION + 1).to_le_bytes());
        assert_eq!(
            open(&KEY, &sealed),
            Err(EnvelopeError::VersionMismatch {
                found: FORMAT_VERSION + 1,
                expected: FORMAT_VERSION
            })
        );
    }

    #[test]
    fn a_short_or_foreign_file_refuses() {
        let sealed = seal(&KEY, b"payload");
        assert!(matches!(
            open(&KEY, &sealed[..sealed.len() - 1]),
            Err(EnvelopeError::PayloadLengthMismatch { .. })
        ));
        assert!(matches!(
            open(&KEY, &sealed[..10]),
            Err(EnvelopeError::Truncated { .. })
        ));
        let mut foreign = sealed.clone();
        foreign[0] = b'X';
        assert_eq!(open(&KEY, &foreign), Err(EnvelopeError::MagicMismatch));
    }

    // ── PERSISTENT COLLECTIONS ──────────────────────────────────────────────────────────────────

    fn table(n: usize) -> im::HashMap<String, i64> {
        (0..n).map(|i| (format!("key-{i}"), i as i64)).collect()
    }

    #[test]
    fn handles_on_one_root_decode_onto_one_root() {
        let map = table(500);
        let vector: im::Vector<i64> = (0..500).collect();
        let value = ((map.clone(), map), (vector.clone(), vector));
        let bytes = encode_root(&value);
        let decoded: (
            (im::HashMap<String, i64>, im::HashMap<String, i64>),
            (im::Vector<i64>, im::Vector<i64>),
        ) = decode_root(&bytes).expect("round trip");
        assert_eq!(decoded, value);
        assert!(decoded.0 .0.ptr_eq(&decoded.0 .1), "two handles on one map root");
        assert!(decoded.1 .0.ptr_eq(&decoded.1 .1), "two handles on one vector root");
        assert!(
            bytes.len() < encode_root(&table(500)).len() + encode_root(&(0..500).collect::<im::Vector<i64>>()).len() + 64,
            "the second handles are written as back-references"
        );
    }

    #[test]
    fn equal_but_separate_collections_stay_separate() {
        let value = (table(200), table(200));
        let decoded: (im::HashMap<String, i64>, im::HashMap<String, i64>) =
            decode_root(&encode_root(&value)).expect("round trip");
        assert_eq!(decoded, value);
        assert!(!decoded.0.ptr_eq(&decoded.1), "sharing must not be invented");
    }

    #[test]
    fn a_version_of_a_map_is_written_as_its_difference() {
        let base = table(2000);
        let grown = base.update("added".to_string(), -1);
        let shrunk = base.without("key-7");
        let replaced = base.update("key-9".to_string(), 99);
        let versions = (base.clone(), grown.clone(), shrunk.clone(), replaced.clone());
        let whole = encode_root(&base).len();
        let bytes = encode_root(&versions);
        assert!(
            bytes.len() < whole + whole / 4,
            "three versions cost {} bytes beyond a base of {whole}",
            bytes.len() - whole
        );
        let decoded: (
            im::HashMap<String, i64>,
            im::HashMap<String, i64>,
            im::HashMap<String, i64>,
            im::HashMap<String, i64>,
        ) = decode_root(&bytes).expect("round trip");
        assert_eq!(decoded, versions);
        // Negative control: the same versions as separate allocations are written whole.
        let separate = (table(2000), table(2000).update("added".to_string(), -1));
        assert!(encode_root(&separate).len() > 2 * whole - 64);
    }

    #[test]
    fn consecutive_versions_cost_their_updates() {
        // An accumulator: each version is the last plus one entry, as a per-module table is.
        let mut versions = vec![table(2000)];
        for i in 0..300 {
            let next = versions[i].update(format!("added-{i}"), i as i64);
            versions.push(next);
        }
        let whole = encode_root(&versions[0]).len();
        let bytes = encode_root(&versions);
        let per_version = (bytes.len() - whole) / 300;
        // A version is its one new entry plus framing. An entry the update merely copied into a new
        // node is the same value, so it is not written again.
        assert!(per_version < 48, "{per_version} bytes per version");
        let decoded: Vec<im::HashMap<String, i64>> = decode_root(&bytes).expect("round trip");
        assert_eq!(decoded, versions);
    }

    #[test]
    fn a_difference_that_does_not_apply_refuses() {
        // A whole map {"a": 1}, then a difference from it that removes "b", which it does not hold.
        let mut enc = Encoder::new();
        enc.byte(COLL_NEW);
        enc.length(1);
        "a".to_string().encode(&mut enc);
        1i64.encode(&mut enc);
        enc.byte(COLL_DIFF);
        enc.varint(0);
        enc.length(1);
        enc.length(1);
        "b".to_string().encode(&mut enc);
        enc.length(0);
        let r: Result<(im::HashMap<String, i64>, im::HashMap<String, i64>), _> =
            decode_root(&enc.out);
        assert!(
            matches!(r, Err(DecodeError::DifferenceInconsistent { id: 0, .. })),
            "{r:?}"
        );
    }

    #[test]
    fn a_unique_allocation_is_written_without_an_id() {
        let unique = Rc::new(5u64);
        assert_eq!(encode_root(&unique)[0], RC_UNIQUE);
        let shared = Rc::new(5u64);
        let pair = (shared.clone(), shared);
        assert_eq!(encode_root(&pair)[0], RC_NEW);
    }

    // ── THE STREAMING ENVELOPE ──────────────────────────────────────────────────────────────────

    #[test]
    fn sha256_streams_to_the_one_shot_digest() {
        let abc = private_sha256(b"abc");
        assert_eq!(
            abc[..4],
            [0xba, 0x78, 0x16, 0xbf],
            "FIPS 180-4 test vector for \"abc\""
        );
        let message: Vec<u8> = (0..1000u32).map(|i| (i * 7) as u8).collect();
        for step in [1, 3, 63, 64, 65, 999] {
            let mut d = Sha256::new();
            message.chunks(step).for_each(|c| d.update(c));
            assert_eq!(d.finish(), private_sha256(&message), "chunks of {step}");
        }
    }

    #[test]
    fn a_streamed_envelope_is_the_in_memory_envelope() {
        let root = (diamond(), table(300));
        let (cursor, size) =
            seal_root_to(&KEY, &root, std::io::Cursor::new(Vec::new())).expect("seal");
        let streamed = cursor.into_inner();
        assert_eq!(size as usize, streamed.len());
        assert_eq!(streamed, seal(&KEY, &encode_root(&root)));
        let opened: (Rc<Node>, im::HashMap<String, i64>) =
            open_root_from(&KEY, &mut streamed.as_slice(), size).expect("open");
        assert_eq!(opened, root);
    }

    #[test]
    fn a_streamed_envelope_refuses_damage_by_its_cause() {
        let sealed = seal(&KEY, &encode_root(&diamond()));
        let size = sealed.len() as u64;
        let mut flipped = sealed.clone();
        flipped[ENVELOPE_HEADER + 3] ^= 0x01;
        let r: Result<Rc<Node>, _> = open_root_from(&KEY, &mut flipped.as_slice(), size);
        assert_eq!(r, Err(OpenError::Envelope(EnvelopeError::DigestMismatch)));
        let r: Result<Rc<Node>, _> =
            open_root_from(&KEY, &mut &sealed[..sealed.len() - 1], size - 1);
        assert!(
            matches!(r, Err(OpenError::Envelope(EnvelopeError::PayloadLengthMismatch { .. }))),
            "{r:?}"
        );
        let r: Result<Rc<Node>, _> = open_root_from(&[8u8; 32], &mut sealed.as_slice(), size);
        assert_eq!(r, Err(OpenError::Envelope(EnvelopeError::KeyMismatch)));
        // A payload that hashes correctly and does not decode is a codec refusal, not damage.
        let undecodable = seal(&KEY, &[7]);
        let r: Result<Rc<String>, _> = open_root_from(
            &KEY,
            &mut undecodable.as_slice(),
            undecodable.len() as u64,
        );
        assert!(
            matches!(r, Err(OpenError::Decode(DecodeError::UnknownTag { tag: 7, .. }))),
            "{r:?}"
        );
    }

}
