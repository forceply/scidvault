//! Optional typed driver operations. Discovery and negotiation occur once per
//! operation, never per record or move. This is not a binary plugin ABI.
use crate::{read::ClassifiedError, record::Error};

/// The semantic version of an operation, independent of crate and wire versions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Version {
    pub major: u16,
    pub minor: u16,
    pub patch: u16,
}
impl Version {
    /// Major zero is deliberately exact-only: no stability is implied.
    pub fn supports(self, required: Self) -> bool {
        self.major == required.major
            && if self.major == 0 {
                self == required
            } else {
                (self.minor, self.patch) >= (required.minor, required.patch)
            }
    }
}

/// Stable schema identity, not a Rust type name or a serialization format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SchemaId {
    namespace: &'static str,
    name: &'static str,
    revision: u16,
}
impl SchemaId {
    pub const fn new(namespace: &'static str, name: &'static str, revision: u16) -> Self {
        Self {
            namespace,
            name,
            revision,
        }
    }
    pub fn validate(self) -> Result<(), Error> {
        if !namespace(self.namespace) || !identifier(self.name) || self.revision == 0 {
            return Err(Error::Invalid("extension schema identity".into()));
        }
        Ok(())
    }
    pub const fn namespace(self) -> &'static str {
        self.namespace
    }
    pub const fn name(self) -> &'static str {
        self.name
    }
    pub const fn revision(self) -> u16 {
        self.revision
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Effect {
    ReadOnly,
    Mutating,
}

/// Discoverable operation metadata. No executable code, native pointers, or
/// credentials are encoded in this value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Descriptor {
    namespace: &'static str,
    name: &'static str,
    version: Version,
    request: SchemaId,
    response: SchemaId,
    effect: Effect,
}
impl Descriptor {
    pub const fn new(
        namespace: &'static str,
        name: &'static str,
        version: Version,
        request: SchemaId,
        response: SchemaId,
        effect: Effect,
    ) -> Self {
        Self {
            namespace,
            name,
            version,
            request,
            response,
            effect,
        }
    }
    pub const fn namespace(self) -> &'static str {
        self.namespace
    }
    pub const fn name(self) -> &'static str {
        self.name
    }
    pub const fn version(self) -> Version {
        self.version
    }
    pub const fn request(self) -> SchemaId {
        self.request
    }
    pub const fn response(self) -> SchemaId {
        self.response
    }
    pub const fn effect(self) -> Effect {
        self.effect
    }

    pub fn validate(self) -> Result<(), Error> {
        if !namespace(self.namespace) || !identifier(self.name) {
            return Err(Error::Invalid("extension operation identity".into()));
        }
        self.request.validate()?;
        self.response.validate()
    }

    /// Compatibility is deliberately conservative: schema identity and effect
    /// must match exactly, even when semantic versions are compatible.
    pub fn negotiate(self, required: Self) -> Result<Self, Error> {
        self.validate()?;
        required.validate()?;
        if self.namespace != required.namespace
            || self.name != required.name
            || !self.version.supports(required.version)
            || self.request != required.request
            || self.response != required.response
            || self.effect != required.effect
        {
            return Err(Error::Unsupported("extension contract"));
        }
        Ok(self)
    }
}
const fn identifier_part(bytes: &[u8], start: usize, end: usize) -> bool {
    if end <= start
        || end - start > 63
        || !bytes[start].is_ascii_lowercase()
        || !bytes[end - 1].is_ascii_alphanumeric()
    {
        return false;
    }
    let mut i = start;
    while i < end {
        let b = bytes[i];
        if !b.is_ascii_lowercase() && !b.is_ascii_digit() && b != b'-' {
            return false;
        }
        i += 1;
    }
    true
}
pub(crate) const fn identifier(s: &str) -> bool {
    identifier_part(s.as_bytes(), 0, s.len())
}
pub(crate) const fn namespace(s: &str) -> bool {
    if s.len() > 253 {
        return false;
    }
    let bytes = s.as_bytes();
    let mut start = 0;
    let mut i = 0;
    let mut dotted = false;
    while i < bytes.len() {
        if bytes[i] == b'.' {
            if !identifier_part(bytes, start, i) {
                return false;
            }
            start = i + 1;
            dotted = true;
        }
        i += 1;
    }
    dotted && identifier_part(bytes, start, bytes.len())
}

/// An external crate defines its request and response types together with
/// stable semantic/schema identities. No registry or serialization is required.
pub trait Extension {
    type Request;
    type Response;
    const DESCRIPTOR: Descriptor;
}

/// Optional statically dispatched driver SPI. Advertising is scoped to the
/// actual database/session (e.g. a format revision may not support an operation).
/// Implementations must honor cancellation and snapshot rules of that scope.
pub trait ExtensionOperation<E: Extension> {
    type Error: ClassifiedError + From<Error>;
    fn advertised(&self) -> Option<Descriptor>;
    /// Driver implementation hook. Consumers should call `invoke`.
    /// Implementors must reject unsupported direct invocations themselves.
    fn execute(&self, request: E::Request) -> Result<E::Response, Self::Error>;
}

/// Validate the required contract before executing a typed operation. Missing
/// support or incompatible versions/schemas cannot trigger the implementation.
pub fn invoke<E: Extension, D: ExtensionOperation<E>>(
    driver: &D,
    request: E::Request,
) -> Result<E::Response, D::Error> {
    E::DESCRIPTOR.validate()?;
    driver
        .advertised()
        .ok_or(Error::Unsupported("extension operation"))?
        .negotiate(E::DESCRIPTOR)?;
    driver.execute(request)
}

/// An external predicate defines its exact semantic identity and a canonical
/// parameter encoding. Encoding runs during query construction, not replay.
/// The schema must document its canonical byte representation; distinct
/// semantic parameters must never share an encoding.
pub trait QueryPredicate {
    type Parameters;
    const DESCRIPTOR: Descriptor;
    fn encode(parameters: &Self::Parameters) -> Result<Vec<u8>, Error>;
}

/// Canonical immutable predicate binding. This is query data, not executable
/// code, and contains no dynamic callable or per-record trait object.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Predicate {
    // The associated descriptor is immutable, compiler-promoted data.
    // Keep it outside the inline expression: ordinary built-in predicates
    // must not pay the size cost of a driver extension schema.
    descriptor: &'static Descriptor,
    parameters: Box<[u8]>,
}
impl Predicate {
    pub const MAX_PARAMETER_BYTES: usize = 16 * 1024;
    pub fn new<P: QueryPredicate>(parameters: &P::Parameters) -> Result<Self, Error> {
        P::DESCRIPTOR.validate()?;
        if P::DESCRIPTOR.effect() != Effect::ReadOnly {
            return Err(Error::Invalid("mutating query predicate".into()));
        }
        let parameters = P::encode(parameters)?;
        if parameters.len() > Self::MAX_PARAMETER_BYTES {
            return Err(Error::ResourceLimit);
        }
        Ok(Self {
            descriptor: &P::DESCRIPTOR,
            parameters: parameters.into_boxed_slice(),
        })
    }
    pub const fn descriptor(&self) -> Descriptor {
        *self.descriptor
    }
    pub fn parameters(&self) -> &[u8] {
        &self.parameters
    }
    pub(crate) fn validate(&self) -> crate::query::Result<()> {
        self.descriptor
            .validate()
            .map_err(|_| crate::query::QueryError::Invalid("extension predicate identity"))?;
        if self.descriptor.effect() != Effect::ReadOnly
            || self.parameters.len() > Self::MAX_PARAMETER_BYTES
        {
            return Err(crate::query::QueryError::Invalid(
                "extension predicate binding",
            ));
        }
        Ok(())
    }
}
