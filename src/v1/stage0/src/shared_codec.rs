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
//! and two equal values that were separate allocations stay separate.
//!
//! EVERY MALFORMED INPUT IS A TYPED REFUSAL, never a panic and never a plausible value: truncation,
//! an unknown tag, a back-reference to an id not yet assigned, a back-reference into an allocation
//! still being decoded (a cycle), a back-reference to an allocation of another type, invalid UTF-8,
//! a length larger than the remaining input, and bytes left over after the root. The envelope
//! (`seal` / `open`) adds the format version, the request key the payload was stored under, and a
//! SHA-256 of the payload, checked before a byte of the payload is decoded.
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

use std::any::{Any, TypeId};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;
use std::hash::{BuildHasher, Hash};
use std::rc::Rc;


const RC_NEW: u8 = 0;
const RC_BACK: u8 = 1;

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

/// The encoding side: the output bytes and the table of allocations already written.
pub struct Encoder {
    out: Vec<u8>,
    seen: HashMap<(usize, TypeId), u64>,
    next_id: u64,
}

impl Encoder {
    fn new() -> Self {
        Encoder {
            out: Vec::new(),
            seen: HashMap::new(),
            next_id: 0,
        }
    }

    pub fn byte(&mut self, b: u8) {
        self.out.push(b);
    }

    pub fn bytes(&mut self, b: &[u8]) {
        self.out.extend_from_slice(b);
    }

    pub fn varint(&mut self, mut v: u64) {
        loop {
            let low = (v & 0x7f) as u8;
            v >>= 7;
            if v == 0 {
                self.out.push(low);
                return;
            }
            self.out.push(low | 0x80);
        }
    }

    pub fn length(&mut self, n: usize) {
        self.varint(n as u64);
    }
}

/// The decoding side: the input, the read position, and the allocations decoded so far. A slot is
/// `None` while its value is still being decoded, so a back-reference into it is a cycle.
pub struct Decoder<'a> {
    input: &'a [u8],
    pos: usize,
    table: Vec<Option<Rc<dyn Any>>>,
}

impl<'a> Decoder<'a> {
    fn new(input: &'a [u8]) -> Self {
        Decoder {
            input,
            pos: 0,
            table: Vec::new(),
        }
    }

    pub fn position(&self) -> usize {
        self.pos
    }

    pub fn remaining(&self) -> usize {
        self.input.len() - self.pos
    }

    pub fn byte(&mut self) -> Result<u8, DecodeError> {
        match self.input.get(self.pos) {
            Some(b) => {
                self.pos += 1;
                Ok(*b)
            }
            None => Err(DecodeError::Truncated {
                at: self.pos,
                wanted: 1,
            }),
        }
    }

    pub fn bytes(&mut self, n: usize) -> Result<&'a [u8], DecodeError> {
        if self.remaining() < n {
            return Err(DecodeError::Truncated {
                at: self.pos,
                wanted: n - self.remaining(),
            });
        }
        let s = &self.input[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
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
    let mut dec = Decoder::new(bytes);
    let v = T::decode(&mut dec)?;
    if dec.remaining() != 0 {
        return Err(DecodeError::TrailingBytes {
            at: dec.pos,
            remaining: dec.remaining(),
        });
    }
    Ok(v)
}

impl<T: SharedCodec + 'static> SharedCodec for Rc<T> {
    fn encode(&self, enc: &mut Encoder) {
        let key = (Rc::as_ptr(self) as *const () as usize, TypeId::of::<T>());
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
        match dec.tag(2, "Rc")? {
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
        a.copy_from_slice(b);
        Ok(f64::from_bits(u64::from_le_bytes(a)))
    }
}

impl SharedCodec for char {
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
    fn encode(&self, enc: &mut Encoder) {
        enc.length(self.len());
        enc.bytes(self.as_bytes());
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        let n = dec.length()?;
        let at = dec.position();
        let b = dec.bytes(n)?;
        String::from_utf8(b.to_vec()).map_err(|_| DecodeError::InvalidUtf8 { at })
    }
}

impl<T: SharedCodec> SharedCodec for Option<T> {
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

impl<T: SharedCodec + Clone> SharedCodec for im::Vector<T> {
    fn encode(&self, enc: &mut Encoder) {
        enc.length(self.len());
        self.iter().for_each(|v| v.encode(enc));
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        let n = dec.length()?;
        let mut out = im::Vector::new();
        for _ in 0..n {
            out.push_back(T::decode(dec)?);
        }
        Ok(out)
    }
}

impl<T: SharedCodec + Ord + Clone> SharedCodec for im::OrdSet<T> {
    fn encode(&self, enc: &mut Encoder) {
        enc.length(self.len());
        self.iter().for_each(|v| v.encode(enc));
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        let n = dec.length()?;
        let mut out = im::OrdSet::new();
        for _ in 0..n {
            out.insert(T::decode(dec)?);
        }
        Ok(out)
    }
}

impl<K: SharedCodec + Ord + Clone, V: SharedCodec + Clone> SharedCodec for im::OrdMap<K, V> {
    fn encode(&self, enc: &mut Encoder) {
        enc.length(self.len());
        self.iter().for_each(|(k, v)| {
            k.encode(enc);
            v.encode(enc);
        });
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        let n = dec.length()?;
        let mut out = im::OrdMap::new();
        for _ in 0..n {
            let k = K::decode(dec)?;
            out.insert(k, V::decode(dec)?);
        }
        Ok(out)
    }
}

impl<K, V, S> SharedCodec for im::HashMap<K, V, S>
where
    K: SharedCodec + Hash + Eq + Clone,
    V: SharedCodec + Clone,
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
        let mut out = im::HashMap::with_hasher(S::default());
        for _ in 0..n {
            let k = K::decode(dec)?;
            out.insert(k, V::decode(dec)?);
        }
        Ok(out)
    }
}

impl<K, S> SharedCodec for im::HashSet<K, S>
where
    K: SharedCodec + Hash + Eq + Clone,
    S: BuildHasher + Default,
{
    fn encode(&self, enc: &mut Encoder) {
        enc.length(self.len());
        self.iter().for_each(|k| k.encode(enc));
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        let n = dec.length()?;
        let mut out = im::HashSet::with_hasher(S::default());
        for _ in 0..n {
            out.insert(K::decode(dec)?);
        }
        Ok(out)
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
pub const FORMAT_VERSION: u32 = 1;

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

fn private_sha256(message: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let bit_len = (message.len() as u64).wrapping_mul(8);
    let mut blocks: Vec<u8> = message.to_vec();
    blocks.push(0x80);
    while blocks.len() % 64 != 56 {
        blocks.push(0);
    }
    blocks.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in blocks.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4], chunk[i * 4 + 1], chunk[i * 4 + 2], chunk[i * 4 + 3],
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
    let mut out = [0u8; 32];
    for i in 0..8 {
        out[i * 4..i * 4 + 4].copy_from_slice(&h[i].to_be_bytes());
    }
    out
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
}
