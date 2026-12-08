//! Less common owned metadata, never constructed by indexed queries.
use super::*;
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AdditionalMetadata {
    pub event_date: Fact<PartialDate>,
    pub award_method: Fact<AwardMethod>,
    /// Additional rating kinds; ordinary Elo belongs exclusively to Header.
    /// Its range and absent/undecodable representation remain a review item.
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
            award_method: Fact::Unsupported,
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
        self.ratings.iter().all(|rs| {
            rs.iter().enumerate().all(|(i, r)| {
                r.kind != RatingKind::ELO
                    && !matches!(r.value, Fact::Value(0))
                    && !rs[..i].iter().any(|a| a.kind == r.kind)
            })
        }) && [CountUnit::Plies, CountUnit::FullMoves]
            .into_iter()
            .all(|u| !matches!(self.count(u),Fact::Value(c) if c.unit!=u || !c.valid()))
            && !matches!(self.event_date,Fact::Value(d) if !d.valid())
    }
}
