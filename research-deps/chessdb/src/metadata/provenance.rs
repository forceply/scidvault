//! Namespaced source evidence. Never interpreted as a universal metadata fact.
//! Small native payloads are inline; no per-record registry or dynamic call.
use crate::{GameId, record::Error};
use std::borrow::Cow;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Bytes {
    Inline { len: u8, data: [u8; 24] },
    Heap(Box<[u8]>),
}
impl Bytes {
    #[inline]
    fn new(bytes: &[u8]) -> Self {
        if bytes.len() <= 24 {
            let mut data = [0; 24];
            data[..bytes.len()].copy_from_slice(bytes);
            Self::Inline {
                len: bytes.len() as u8,
                data,
            }
        } else {
            Self::Heap(bytes.into())
        }
    }
    fn as_slice(&self) -> &[u8] {
        match self {
            Self::Inline { len, data } => &data[..usize::from(*len)],
            Self::Heap(bytes) => bytes,
        }
    }
}

/// Validated immutable schema descriptor. Construct this as a constant in
/// a driver crate; checking names never enters its record projection loop.
#[derive(Debug)]
pub struct ProvenanceSchema {
    namespace: &'static str,
    schema: &'static str,
    revision: u16,
}
impl ProvenanceSchema {
    pub const fn new(namespace: &'static str, schema: &'static str, revision: u16) -> Self {
        assert!(
            crate::extension::namespace(namespace)
                && crate::extension::identifier(schema)
                && revision != 0,
            "invalid static provenance schema"
        );
        Self {
            namespace,
            schema,
            revision,
        }
    }
}
#[derive(Clone, Debug)]
enum Schema {
    Static(&'static ProvenanceSchema),
    Owned(Box<OwnedSchema>),
}
#[derive(Clone, Debug)]
struct OwnedSchema {
    namespace: Cow<'static, str>,
    schema: Cow<'static, str>,
    revision: u16,
}

/// A driver-defined, versioned schema with exact opaque evidence bytes.
/// The local record identity is meaningful only in the original source
/// context; it is never the destination GameId or a globally unique ID.
/// Portable predicates use semantic facts instead of decoding these bytes.
#[derive(Clone, Debug)]
pub struct SourceProvenance {
    schema: Schema,
    source_record: Option<GameId>,
    origin: Option<crate::query::Snapshot>,
    bytes: Bytes,
}
impl PartialEq for SourceProvenance {
    fn eq(&self, other: &Self) -> bool {
        self.matches(other.namespace(), other.schema(), other.revision())
            && self.origin == other.origin
            && self.source_record == other.source_record
            && self.bytes() == other.bytes()
    }
}
impl Eq for SourceProvenance {}
impl SourceProvenance {
    pub const MAX_BYTES: usize = 64 * 1024;
    pub fn new(
        namespace: impl Into<Cow<'static, str>>,
        schema: impl Into<Cow<'static, str>>,
        revision: u16,
        source_record: Option<GameId>,
        bytes: &[u8],
    ) -> Result<Self, Error> {
        let namespace = namespace.into();
        let schema = schema.into();
        if !crate::extension::namespace(&namespace)
            || !crate::extension::identifier(&schema)
            || revision == 0
        {
            return Err(Error::Invalid("source provenance schema".into()));
        }
        if bytes.len() > Self::MAX_BYTES {
            return Err(Error::ResourceLimit);
        }
        Ok(Self {
            schema: Schema::Owned(Box::new(OwnedSchema {
                namespace,
                schema,
                revision,
            })),
            source_record,
            origin: None,
            bytes: Bytes::new(bytes),
        })
    }
    /// Allocation-free construction for a validated static descriptor and
    /// an inline payload of up to 24 bytes.
    #[inline]
    pub fn from_static(
        schema: &'static ProvenanceSchema,
        source_record: Option<GameId>,
        bytes: &[u8],
    ) -> Result<Self, Error> {
        if bytes.len() > Self::MAX_BYTES {
            return Err(Error::ResourceLimit);
        }
        Ok(Self {
            schema: Schema::Static(schema),
            source_record,
            origin: None,
            bytes: Bytes::new(bytes),
        })
    }
    pub fn with_origin(mut self, origin: crate::query::Snapshot) -> Self {
        self.origin = Some(origin);
        self
    }
    pub fn view(&self) -> ProvenanceView<'_> {
        ProvenanceView {
            namespace: self.namespace(),
            schema: self.schema(),
            revision: self.revision(),
            origin: self.origin,
            source_record: self.source_record,
            bytes: self.bytes(),
        }
    }
    pub fn namespace(&self) -> &str {
        match &self.schema {
            Schema::Static(s) => s.namespace,
            Schema::Owned(s) => &s.namespace,
        }
    }
    pub fn schema(&self) -> &str {
        match &self.schema {
            Schema::Static(s) => s.schema,
            Schema::Owned(s) => &s.schema,
        }
    }
    pub fn revision(&self) -> u16 {
        match &self.schema {
            Schema::Static(s) => s.revision,
            Schema::Owned(s) => s.revision,
        }
    }
    pub fn source_record(&self) -> Option<GameId> {
        self.source_record
    }
    pub fn bytes(&self) -> &[u8] {
        self.bytes.as_slice()
    }
    pub fn matches(&self, namespace: &str, schema: &str, revision: u16) -> bool {
        self.namespace() == namespace && self.schema() == schema && self.revision() == revision
    }
}
#[cfg(feature = "serde")]
impl serde::Serialize for SourceProvenance {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut st = s.serialize_struct("SourceProvenance", 6)?;
        st.serialize_field("namespace", self.namespace())?;
        st.serialize_field("schema", self.schema())?;
        st.serialize_field("revision", &self.revision())?;
        st.serialize_field("source_record", &self.source_record)?;
        st.serialize_field("origin", &self.origin)?;
        st.serialize_field("bytes", self.bytes())?;
        st.end()
    }
}
#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for SourceProvenance {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        struct Wire {
            namespace: String,
            schema: String,
            revision: u16,
            source_record: Option<GameId>,
            origin: Option<crate::query::Snapshot>,
            bytes: Vec<u8>,
        }
        let w = Wire::deserialize(d)?;
        Self::new(w.namespace, w.schema, w.revision, w.source_record, &w.bytes)
            .map(|mut p| {
                p.origin = w.origin;
                p
            })
            .map_err(serde::de::Error::custom)
    }
}

/// A source-scoped native evidence view. The optional snapshot identifies
/// the origin, not the destination of a later conversion. The view borrows
/// both schema identity and payload, even for large native index entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProvenanceView<'a> {
    pub namespace: &'a str,
    pub schema: &'a str,
    pub revision: u16,
    pub origin: Option<crate::query::Snapshot>,
    pub source_record: Option<GameId>,
    pub bytes: &'a [u8],
}
impl<'a> ProvenanceView<'a> {
    pub fn from_static(
        schema: &'static ProvenanceSchema,
        origin: Option<crate::query::Snapshot>,
        source_record: Option<GameId>,
        bytes: &'a [u8],
    ) -> Result<Self, Error> {
        if bytes.len() > SourceProvenance::MAX_BYTES {
            return Err(Error::ResourceLimit);
        }
        Ok(Self {
            namespace: schema.namespace,
            schema: schema.schema,
            revision: schema.revision,
            origin,
            source_record,
            bytes,
        })
    }
}
/// Optional native evidence access. A driver's record visitor can implement
/// this trait on an existing borrowed view; no owned payload is required.
pub trait BorrowedProvenance {
    type Error;
    fn visit_provenance<V>(
        &self,
        visit: impl FnMut(ProvenanceView<'_>) -> Result<(), V>,
    ) -> Result<(), crate::read::VisitError<Self::Error, V>>;
}
