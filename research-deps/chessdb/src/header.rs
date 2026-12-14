//! Portable borrowed, selected-field header access. Native query execution
//! does not need to materialize this projection or route through this trait.
use crate::{
    GameId,
    query::{EcoCode, Fact, Field, MetadataView, PartialDate, Score},
    read::Session,
    record::Error,
};

/// Origin of a supported field. Indexed includes separately stored entity
/// tables; it does not promise a particular data structure or O(1) lookup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Origin {
    Indexed,
    BodyDerived,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Value<'a> {
    Text(Fact<&'a str>),
    Number(Fact<u32>),
    Date(Fact<PartialDate>),
    Score(Fact<Score>),
    AwardMethod(Fact<crate::metadata::AwardMethod>),
    Eco(Fact<EcoCode>),
    TimeControls(Fact<crate::metadata::TimeControls>),
    ReportedCount(Fact<crate::metadata::ReportedCount>),
}
/// A transient projection of the requested fields, borrowing the driver's
/// view. Drivers can reuse native scratch and names across the entire batch.
pub struct Projection<'a, V> {
    fields: &'a [Field],
    view: &'a V,
}
impl<'a, V: MetadataView> Projection<'a, V> {
    pub fn new(fields: &'a [Field], view: &'a V) -> Self {
        Self { fields, view }
    }
    pub fn fields(&self) -> &[Field] {
        self.fields
    }
    /// None means not requested. A requested absent or undecodable field
    /// remains a Fact; it is never synthesized as an empty string or zero.
    pub fn get(&self, field: Field) -> Option<Value<'_>> {
        if !self.fields.contains(&field) {
            return None;
        }
        Some(match field {
            Field::Text(f) => Value::Text(self.view.text(f)),
            Field::Number(f) => Value::Number(self.view.number(f)),
            Field::Date => Value::Date(self.view.date()),
            Field::EventDate => Value::Date(self.view.event_date()),
            Field::Rating(side, kind) => Value::Number(self.view.rating(side, kind)),
            Field::ReportedCount(unit) => Value::ReportedCount(self.view.reported_count(unit)),
            Field::Score => Value::Score(self.view.score()),
            Field::AwardMethod => Value::AwardMethod(self.view.award_method()),
            Field::EcoCode => Value::Eco(self.view.eco_code()),
            Field::TimeControl => Value::TimeControls(self.view.time_controls()),
        })
    }
}
/// Explicit permission to touch game bodies for a requested fact. An
/// indexed-only request never silently becomes a replay operation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Demand {
    #[default]
    IndexedOnly,
    AllowBodyDerived,
}

/// Borrowed batch, preserving input order and duplicates. No allocation.
#[derive(Clone, Copy, Debug)]
pub struct Request<'a> {
    pub ids: &'a [GameId],
    pub fields: &'a [Field],
    pub demand: Demand,
}
impl<'a> Request<'a> {
    pub fn indexed(ids: &'a [GameId], fields: &'a [Field]) -> Self {
        Self {
            ids,
            fields,
            demand: Demand::IndexedOnly,
        }
    }
    pub fn validate(self, reader: &impl HeaderReader) -> Result<(), Error> {
        if self.ids.len() > reader.max_header_batch().get() || self.fields.len() > 64 {
            return Err(Error::ResourceLimit);
        }
        for &field in self.fields {
            match (reader.field_origin(field), self.demand) {
                (Some(Origin::Indexed), _)
                | (Some(Origin::BodyDerived), Demand::AllowBodyDerived) => (),
                _ => return Err(Error::Unsupported("header projection demand")),
            }
        }
        Ok(())
    }
}

/// Preserve the caller's error without translating it into a database error.
pub trait Visitor {
    type Error;
    fn header<V: MetadataView>(
        &mut self,
        id: GameId,
        view: Projection<'_, V>,
    ) -> Result<(), Self::Error>;
}
/// Header-only capability, separate from complete record and query profiles.
/// Validate the entire request before delivery. Preserve input order and
/// duplicates; a native or visitor error can follow a delivered prefix.
/// The visitor's first failure must stop delivery and be returned unchanged.
pub trait HeaderReader: Session {
    fn field_origin(&self, field: Field) -> Option<Origin>;
    fn max_header_batch(&self) -> std::num::NonZeroUsize;
    fn visit_headers<V: Visitor>(
        &self,
        request: Request<'_>,
        visitor: &mut V,
    ) -> Result<(), crate::read::VisitError<Self::Error, V::Error>>;
}
