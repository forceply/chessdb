//! Optional owned exchange metadata, not a native storage format.
use super::*;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SparseRatings {
    supported: u32,
    undecodable: u32,
    values: Vec<Rating>,
}
impl SparseRatings {
    /// Set a supplemental rating fact. Ordinary Elo is owned by Header.
    /// Missing and undecodable states do not allocate value entries.
    pub fn set(&mut self, kind: RatingKind, fact: Fact<u32>) -> crate::record::Result<()> {
        if kind == RatingKind::ELO || fact == Fact::Value(0) {
            return Err(crate::record::Error::Invalid("supplemental rating".into()));
        }
        let bit = kind.bit();
        let index = self.values.iter().position(|r| r.kind == kind);
        self.supported &= !bit;
        self.undecodable &= !bit;
        match fact {
            Fact::Unsupported => (),
            Fact::Missing => self.supported |= bit,
            Fact::Undecodable => {
                self.supported |= bit;
                self.undecodable |= bit;
            }
            Fact::Value(v) => {
                self.supported |= bit;
                let rating = Rating {
                    kind,
                    value: Fact::Value(v),
                };
                if let Some(i) = index {
                    self.values[i] = rating;
                } else {
                    let i = self.values.partition_point(|r| r.kind.bit() < bit);
                    self.values.insert(i, rating);
                }
                return Ok(());
            }
        }
        if let Some(i) = index {
            self.values.remove(i);
        }
        Ok(())
    }
    #[inline]
    pub fn get(&self, kind: RatingKind) -> Fact<u32> {
        let bit = kind.bit();
        if self.supported & bit == 0 {
            return Fact::Unsupported;
        }
        if self.undecodable & bit != 0 {
            return Fact::Undecodable;
        }
        self.values
            .iter()
            .find(|r| r.kind == kind)
            .map_or(Fact::Missing, |r| r.value)
    }
    /// Present values only, not one allocation/entry per supported kind.
    pub fn values(&self) -> &[Rating] {
        &self.values
    }
    fn valid(&self) -> bool {
        self.supported & !((1u32 << 30) - 1) == 0
            && self.supported & RatingKind::ELO.bit() == 0
            && self.undecodable & !self.supported == 0
            && self.values.iter().enumerate().all(|(i, r)| {
                matches!(r.value,Fact::Value(n) if n>0)
                    && self.supported & r.kind.bit() != 0
                    && self.undecodable & r.kind.bit() == 0
                    && (i == 0 || self.values[i - 1].kind.bit() < r.kind.bit())
            })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MetadataDetails {
    pub ratings: [SparseRatings; 2],
    pub provenance: Vec<SourceProvenance>,
    pub undecodable_text: Vec<TextField>,
}

/// Builder and borrowed scalar facts. Neither is a physical format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MetadataScalars {
    pub event_date: Fact<PartialDate>,
    pub award_method: Fact<AwardMethod>,
    pub counts: [Fact<ReportedCount>; 2],
}
impl Default for MetadataScalars {
    fn default() -> Self {
        Self {
            event_date: Fact::Unsupported,
            award_method: Fact::Unsupported,
            counts: [Fact::Unsupported; 2],
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RichMetadata {
    pub scalars: MetadataScalars,
    pub details: MetadataDetails,
}
/// Zero allocations for absent metadata, exactly one outer allocation for
/// either populated shape. Build details before choosing a representation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AdditionalMetadata {
    #[default]
    Absent,
    Scalars(Box<MetadataScalars>),
    Rich(Box<RichMetadata>),
}
impl AdditionalMetadata {
    pub fn new(scalars: MetadataScalars, details: MetadataDetails) -> Self {
        if details == MetadataDetails::default() {
            if scalars == MetadataScalars::default() {
                Self::Absent
            } else {
                Self::Scalars(Box::new(scalars))
            }
        } else {
            Self::Rich(Box::new(RichMetadata { scalars, details }))
        }
    }
    #[inline]
    pub fn scalars(&self) -> MetadataScalars {
        match self {
            Self::Absent => MetadataScalars::default(),
            Self::Scalars(s) => **s,
            Self::Rich(r) => r.scalars,
        }
    }
    #[inline]
    pub fn details(&self) -> Option<&MetadataDetails> {
        match self {
            Self::Rich(r) => Some(&r.details),
            _ => None,
        }
    }
    pub fn rating(&self, side: PlayerSide, kind: RatingKind) -> Fact<u32> {
        self.details().map_or(Fact::Unsupported, |d| {
            d.ratings[match side {
                PlayerSide::White => 0,
                PlayerSide::Black => 1,
            }]
            .get(kind)
        })
    }
    pub fn count(&self, unit: CountUnit) -> Fact<ReportedCount> {
        self.scalars().counts[match unit {
            CountUnit::Plies => 0,
            CountUnit::FullMoves => 1,
        }]
    }
    pub fn valid_for_record(&self, score: Fact<Score>) -> bool {
        self.valid()
            && (!matches!(self.scalars().award_method, Fact::Value(_))
                || matches!(
                    score,
                    Fact::Value(Score::WhiteWin | Score::BlackWin | Score::Draw | Score::BothLost)
                ))
    }
    pub fn valid(&self) -> bool {
        self.details()
            .is_none_or(|d| d.ratings.iter().all(SparseRatings::valid))
            && [CountUnit::Plies, CountUnit::FullMoves]
                .into_iter()
                .all(|u| !matches!(self.count(u),Fact::Value(c) if c.unit!=u || !c.valid()))
            && !matches!(self.scalars().event_date,Fact::Value(d) if !d.valid())
    }
}
