//! Canonical logical record metadata. Source-specific encoding is evidence,
//! never an input to portable metadata evaluation.
use super::*;
use crate::metadata::{
    AdditionalMetadata, BorrowedProvenance, CountUnit, EcoCode, Fact, MetadataView, NumberField,
    PlayerSide, ProvenanceView, RatingKind, ReportedCount, SourceProvenance, TextField,
    TimeControls,
};
pub use crate::metadata::{Ending, Score, TimeControl};
pub use crate::query::{Eligibility, RecordKind};

impl From<GameResult> for Score {
    fn from(v: GameResult) -> Self {
        match v {
            GameResult::WhiteWin => Self::WhiteWin,
            GameResult::BlackWin => Self::BlackWin,
            GameResult::Draw => Self::Draw,
            GameResult::Unfinished => Self::Unfinished,
            GameResult::Unknown => Self::Unknown,
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NameParts {
    pub last: Option<String>,
    pub first: Option<String>,
}

/// Portable supplemental metadata. Explicit facts distinguish absent,
/// undecodable and unsupported from known values. Source evidence is
/// namespaced and versioned; no ChessBase bit positions are prescribed.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RecordAttributes {
    pub kind: RecordKind,
    pub names: [NameParts; 2],
    pub author: Option<NameParts>,
    pub annotator: Option<String>,
    pub source: Option<String>,
    pub score: Fact<Score>,
    pub eco: Fact<EcoCode>,
    pub chess960: bool,
    pub moves: Option<u32>,
    pub round: Option<u32>,
    pub subround: Option<u32>,
    pub time_controls: Fact<TimeControls>,
    pub provenance: Option<SourceProvenance>,
    pub additional: Option<Box<AdditionalMetadata>>,
}
impl RecordAttributes {
    /// Ordinary explicitly authored record, not a guessed native record kind.
    pub fn authored(game: &Game) -> Result<Self> {
        Ok(Self {
            kind: RecordKind::Game,
            names: Default::default(),
            author: None,
            annotator: None,
            source: None,
            score: match Score::from(game.header.result) {
                Score::Unknown => Fact::Missing,
                score => Fact::Value(score),
            },
            // Textual ECO remains in the header. A structured source code
            // is a separate explicit fact; see effective_eco.
            eco: Fact::Missing,
            chess960: game.start.board()?.is_chess960(),
            moves: None,
            round: None,
            subround: None,
            time_controls: Fact::Missing,
            provenance: None,
            additional: None,
        })
    }
    pub fn effective_eco(&self, header: &Header) -> Fact<EcoCode> {
        match self.eco {
            Fact::Missing => match header.eco.as_deref() {
                None => Fact::Missing,
                Some(s) => s.parse::<EcoCode>().map_or(Fact::Undecodable, Fact::Value),
            },
            fact => fact,
        }
    }
    pub fn validate_playable(&self, game: &Game) -> Result<()> {
        if !matches!(self.kind, RecordKind::Game | RecordKind::Analysis) {
            return Err(Error::Invalid(
                "non-playable record has no game body".into(),
            ));
        }
        if self.chess960 != game.start.board()?.is_chess960() {
            return Err(Error::Invalid("record variant mismatch".into()));
        }
        // The legacy game/header result is the five-way movetext projection.
        // The authoritative database score is this explicit semantic fact.
        let expected = Score::from(game.header.result);
        let consistent = match self.score {
            Fact::Value(Score::Unknown) => false,
            Fact::Value(Score::BothLost) => expected == Score::Unknown,
            Fact::Value(score) => score == expected,
            _ => expected == Score::Unknown,
        };
        if !consistent {
            return Err(Error::Invalid("record score mismatch".into()));
        }
        if self.additional.as_ref().is_some_and(|m| !m.valid())
            || matches!(self.eco, Fact::Value(e) if e.code > 499 || e.extension.is_some_and(|v|!v.valid()))
            || matches!(self.time_controls, Fact::Value(t) if !t.valid())
        {
            return Err(Error::Invalid("invalid semantic metadata".into()));
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlayableRecord {
    pub game: Game,
    pub attributes: RecordAttributes,
}

/// The owned logical record exposes the same metadata vocabulary as native
/// lazy borrowed views. No query engine must construct this owned record.
impl MetadataView for PlayableRecord {
    fn text(&self, field: TextField) -> Fact<&str> {
        let h = &self.game.header;
        let a = &self.attributes;
        if a.additional
            .as_ref()
            .is_some_and(|m| m.undecodable_text.contains(&field))
        {
            return Fact::Undecodable;
        }
        let value = match field {
            TextField::White => h.white.name.as_deref(),
            TextField::Black => h.black.name.as_deref(),
            TextField::Event => h.event.name.as_deref(),
            TextField::Site => h.site.name.as_deref(),
            TextField::Eco => h.eco.as_deref(),
            TextField::Round => h.round.as_deref(),
            TextField::Annotator => a.annotator.as_deref(),
            TextField::Source => a.source.as_deref(),
            TextField::WhiteLastName => a.names[0].last.as_deref(),
            TextField::WhiteFirstName => a.names[0].first.as_deref(),
            TextField::BlackLastName => a.names[1].last.as_deref(),
            TextField::BlackFirstName => a.names[1].first.as_deref(),
            _ => return Fact::Unsupported,
        };
        value
            .filter(|s| !s.is_empty())
            .map_or(Fact::Missing, Fact::Value)
    }
    fn number(&self, field: NumberField) -> Fact<u32> {
        let h = &self.game.header;
        if field == NumberField::Year {
            return match self.date() {
                Fact::Value(d) => Fact::Value(u32::from(d.year)),
                Fact::Missing => Fact::Missing,
                Fact::Undecodable => Fact::Undecodable,
                Fact::Unsupported => Fact::Unsupported,
            };
        }
        let value = match field {
            NumberField::WhiteElo => h.white_elo.filter(|&n| n > 0).map(u32::from),
            NumberField::BlackElo => h.black_elo.filter(|&n| n > 0).map(u32::from),
            NumberField::MainlinePlies => Some(h.mainline_plies),
            NumberField::ReportedMainlineMoves => self.attributes.moves,
            _ => return Fact::Unsupported,
        };
        value.map_or(Fact::Missing, Fact::Value)
    }
    fn date(&self) -> Fact<PartialDate> {
        let d = self.game.header.date;
        crate::query::date_fact(d.year_opt(), d.month, d.day)
    }
    fn event_date(&self) -> Fact<PartialDate> {
        self.attributes
            .additional
            .as_ref()
            .map_or(Fact::Unsupported, |m| m.event_date)
    }
    fn rating(&self, side: PlayerSide, kind: RatingKind) -> Fact<u32> {
        if let Some(m) = &self.attributes.additional {
            let r = m.rating(side, kind);
            if r != Fact::Unsupported {
                return r;
            }
        }
        if kind == RatingKind::ELO {
            self.number(match side {
                PlayerSide::White => NumberField::WhiteElo,
                PlayerSide::Black => NumberField::BlackElo,
            })
        } else {
            Fact::Unsupported
        }
    }
    fn reported_count(&self, unit: CountUnit) -> Fact<ReportedCount> {
        self.attributes
            .additional
            .as_ref()
            .map_or(Fact::Unsupported, |m| m.count(unit))
    }
    fn score(&self) -> Fact<Score> {
        self.attributes.score
    }
    fn eco_code(&self) -> Fact<EcoCode> {
        self.attributes.effective_eco(&self.game.header)
    }
    fn time_controls(&self) -> Fact<TimeControls> {
        self.attributes.time_controls
    }
}

impl BorrowedProvenance for PlayableRecord {
    fn visit_provenance(
        &self,
        mut visit: impl FnMut(ProvenanceView<'_>) -> Result<()>,
    ) -> Result<()> {
        if let Some(p) = &self.attributes.provenance {
            visit(p.view())?;
        }
        if let Some(m) = &self.attributes.additional {
            for p in &m.provenance {
                visit(p.view())?;
            }
        }
        Ok(())
    }
}
