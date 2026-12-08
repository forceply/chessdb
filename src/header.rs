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
pub trait Visitor {
    fn header<V: MetadataView>(&mut self, id: GameId, view: Projection<'_, V>)
    -> Result<(), Error>;
}
/// Header-only capability, separate from complete record and query profiles.
/// Reject unsupported requested fields and over-limit batches before delivery.
/// Preserve input order and duplicates; failures may follow a delivered prefix.
/// No allocation of an owned logical header or full game is required.
pub trait HeaderReader: Session {
    fn field_origin(&self, field: Field) -> Option<Origin>;
    fn max_header_batch(&self) -> std::num::NonZeroUsize;
    fn visit_headers(
        &self,
        ids: &[GameId],
        fields: &[Field],
        visitor: &mut impl Visitor,
    ) -> Result<(), Self::Error>;
}
pub fn validate_request(
    reader: &impl HeaderReader,
    ids: &[GameId],
    fields: &[Field],
) -> Result<(), Error> {
    if ids.len() > reader.max_header_batch().get() || fields.len() > 64 {
        return Err(Error::ResourceLimit);
    }
    if fields
        .iter()
        .any(|f| reader.field_origin(*f) != Some(Origin::Indexed))
    {
        return Err(Error::Unsupported("indexed header projection field"));
    }
    Ok(())
}
