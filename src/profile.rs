//! Discoverable, versioned standard profiles. A profile is a semantic
//! contract, not a feature flag, storage format, or acceleration promise.
use crate::extension::Version;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Profile {
    Read,
    QueryPages,
    QueryWitnesses,
    QueryCount,
    OpeningStatistics,
    OpeningRows,
    OpeningCount,
    RecordStream,
    HeaderProjection,
    LifecycleRead,
    BorrowedRecords,
    BorrowedVariations,
    DurableBatchWriter,
    IdempotentBatchWriter,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SupportedProfile {
    pub profile: Profile,
    pub version: Version,
}
impl SupportedProfile {
    /// Experimental contract revision. Major zero requires exact matching.
    pub const fn experimental(profile: Profile) -> Self {
        Self {
            profile,
            version: Version {
                major: 0,
                minor: 1,
                patch: 0,
            },
        }
    }
}
pub fn supports(profiles: &[SupportedProfile], required: SupportedProfile) -> bool {
    profiles
        .iter()
        .any(|p| p.profile == required.profile && p.version.supports(required.version))
}
