//! Less common owned metadata, never constructed by indexed queries.
use super::*;
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AdditionalMetadata {
    pub event_date: Fact<PartialDate>,
    pub award_method: Fact<AwardMethod>,
    pub counts: [Fact<ReportedCount>; 2],
    /// Rare variable-size facts. Ordinary scalar-only records allocate none.
    pub details: Option<Box<MetadataDetails>>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MetadataDetails {
    /// Additional rating kinds; ordinary Elo belongs exclusively to Header.
    pub ratings: [Vec<Rating>; 2],
    pub provenance: Vec<SourceProvenance>,
    pub undecodable_text: Vec<TextField>,
}
impl Default for AdditionalMetadata {
    fn default() -> Self {
        Self {
            event_date: Fact::Unsupported,
            award_method: Fact::Unsupported,
            counts: [Fact::Unsupported; 2],
            details: None,
        }
    }
}
impl AdditionalMetadata {
    /// Allocate the cold payload only when there are rare facts to retain.
    pub fn details_mut(&mut self) -> &mut MetadataDetails {
        self.details
            .get_or_insert_with(|| Box::new(MetadataDetails::default()))
    }
    pub fn rating(&self, side: PlayerSide, kind: RatingKind) -> Fact<u32> {
        self.details
            .as_ref()
            .and_then(|d| {
                d.ratings[match side {
                    PlayerSide::White => 0,
                    PlayerSide::Black => 1,
                }]
                .iter()
                .find(|r| r.kind == kind)
            })
            .map_or(Fact::Unsupported, |r| r.value)
    }
    pub fn count(&self, unit: CountUnit) -> Fact<ReportedCount> {
        self.counts[match unit {
            CountUnit::Plies => 0,
            CountUnit::FullMoves => 1,
        }]
    }
    /// Validate supplemental facts against the authoritative core score and
    /// the legacy source-reported full-move projection. No duplicate facts
    /// may contradict one another.
    pub fn valid_for_record(&self, score: Fact<Score>, reported_moves: Option<u32>) -> bool {
        self.valid()
            && (!matches!(self.award_method, Fact::Value(_))
                || matches!(
                    score,
                    Fact::Value(Score::WhiteWin | Score::BlackWin | Score::Draw | Score::BothLost)
                ))
            && !matches!((reported_moves,self.count(CountUnit::FullMoves)), (Some(n),Fact::Value(c)) if n!=c.value)
    }
    pub fn valid(&self) -> bool {
        self.details.as_ref().is_none_or(|details| {
            details.ratings.iter().all(|rs| {
                rs.iter().enumerate().all(|(i, r)| {
                    r.kind != RatingKind::ELO
                        && !matches!(r.value, Fact::Value(0))
                        && !rs[..i].iter().any(|a| a.kind == r.kind)
                })
            })
        }) && [CountUnit::Plies, CountUnit::FullMoves]
            .into_iter()
            .all(|u| !matches!(self.count(u),Fact::Value(c) if c.unit!=u || !c.valid()))
            && !matches!(self.event_date,Fact::Value(d) if !d.valid())
    }
}
