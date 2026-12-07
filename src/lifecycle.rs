//! Record lifecycle is orthogonal to playable body kind. This module defines
//! portable inventory facts, not an encoding of a driver's physical flags.
use crate::{GameId, query::RecordKind, read::ReadSession};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RecordState {
    Active,
    MarkedDeleted,
    Inactive,
    Unknown,
}

/// A known kind remains known when the record is marked for deletion.
/// Legacy undifferentiated inactive records may have no known body kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordIdentity {
    pub id: GameId,
    pub kind: Option<RecordKind>,
    pub state: RecordState,
}
impl RecordIdentity {
    pub fn is_playable(self) -> bool {
        matches!(self.kind, Some(RecordKind::Game | RecordKind::Analysis))
    }
}

/// Optional identity inspection including readable deleted records. This
/// does not imply restore, mutation, or support for searching deleted bodies.
pub trait RecordIdentityInspection: ReadSession {
    fn record_identity(&self, id: GameId) -> Result<RecordIdentity, Self::Error>;
}
