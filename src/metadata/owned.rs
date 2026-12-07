//! Less common owned metadata, never constructed by indexed queries.
use super::*;
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AdditionalMetadata {
    pub event_date: Fact<PartialDate>,
    pub ratings: [Vec<Rating>; 2],
    pub counts: [Fact<ReportedCount>; 2],
    /// Additional origin evidence from earlier sources; preserve the original
    /// context when forwarding through another driver.
    pub provenance: Vec<SourceProvenance>,
    /// Invalid text is not an absent name. Raw bytes are carried in provenance.
    pub undecodable_text: Vec<TextField>,
}
impl Default for AdditionalMetadata {
    fn default() -> Self {
        Self {
            event_date: Fact::Unsupported,
            ratings: [vec![], vec![]],
            counts: [Fact::Unsupported; 2],
            provenance: vec![],
            undecodable_text: vec![],
        }
    }
}
impl AdditionalMetadata {
    pub fn rating(&self, side: PlayerSide, kind: RatingKind) -> Fact<u32> {
        self.ratings[match side {
            PlayerSide::White => 0,
            PlayerSide::Black => 1,
        }]
        .iter()
        .find(|r| r.kind == kind)
        .map_or(Fact::Unsupported, |r| r.value)
    }
    pub fn count(&self, unit: CountUnit) -> Fact<ReportedCount> {
        self.counts[match unit {
            CountUnit::Plies => 0,
            CountUnit::FullMoves => 1,
        }]
    }
    pub fn valid(&self) -> bool {
        self.ratings.iter().all(|rs| {
            rs.iter().enumerate().all(|(i, r)| {
                !matches!(r.value, Fact::Value(0)) && !rs[..i].iter().any(|a| a.kind == r.kind)
            })
        }) && [CountUnit::Plies, CountUnit::FullMoves]
            .into_iter()
            .all(|u| !matches!(self.count(u),Fact::Value(c) if c.unit!=u || !c.valid()))
            && !matches!(self.event_date,Fact::Value(d) if !d.valid())
    }
}
