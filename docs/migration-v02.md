# ChessDB 0.2 — canonical native API migration (development)

The owner requires a single current public API before 1.0. Older consumers
may remain on the 0.1 registry release. This is not a compatibility layer.

## Removed shared models

- PositionQuery and Tracker: use FragmentCondition, BoardAtom::Fragment,
  PositionSearch, Window and ReplayPlan. Pattern now compiles a
  FragmentCondition directly and returns Result. The existing bitboard
  kernels and mirror semantics are retained. Persistence is branch-local.
- MetadataQuery, RecordScope, PlayerName, TextsMatch, EloMode/EloQuery,
  EloDifference, ResultSet, Endings and AnyText: express criteria using
  Query / Expr / MetadataAtom / Eligibility / RecordAtom::Terminal.
  No second dialog model in the common library. CLI/UI may parse options
  into the canonical model; do not expose another public query language.
- SearchOptions, Membership and ReadSearch: use QuerySession, PageRequest,
  Cancellation and Page. For single-record evidence use record_witnesses
  with witness_capabilities; Page is ID-only, not an evidence projection.
- ValidationError: use QueryError throughout. No duplicate conversion.

## Portable metadata

- TextField includes WhiteLastName/WhiteFirstName/BlackLastName/
  BlackFirstName, AnalysisTitle/AnalysisAuthor and GuidingTextTitle/
  GuidingTextBody. Native readers expose each only when verified, never
  fabricate a name component by splitting a display name.
- NumberField::ReportedMainlineMoves is the source-reported header count
  (may be capped). MainlinePlies means the exact ply count, not this field.
- MetadataAtom::RatingPair { relation, range }: RatingRelation::Mean,
  WhiteMinusBlack, AbsoluteDifference. Range is signed i32 and inclusive.
  Mean uses exact sum vs twice each bound, never rounded. Both ratings
  must be known and nonzero. Missing yields Unknown, even under NOT;
  needed corrupt data is an error. One/either and both ratings are
  ordinary Boolean combinations of scalar Number predicates.
- MetadataAtom::EcoRange(EcoRange) uses Field::EcoCode and
  MetadataView::eco_code. A verified ECO code has code 0..499, optional
  subcode 0..127. A missing subcode spans the possible subcode interval;
  full inclusion is Yes, disjoint is No, partial overlap Unknown.
  Unknown and invalid codes are not interchangeable. A native known zero
  subcode is Some(0), never None. TextField::Eco remains textual.
- MetadataAtom::fields() enumerates all required fields without allocation.
  Replace former single-field checks, including planner dependency and
  index-eligibility checks. Multi-field relations must not be treated as
  a simple numeric index constraint. Preflight both ratings before I/O.

Use one expression to combine last/first names, swapped colors and scores;
AnyText is an OR of explicitly selected supported fields, not a separate
atom. Missing fields produce Unknown; to treat absent text as excluded
from an any-text search use an explicit Missing predicate as appropriate.
GuidingText body/title are vocabulary only until a backend qualifies them.
The established date-only guiding-text selection uses Eligibility::GuidingTexts
and date criteria. Never advertise a body search solely because the enum
variant exists. Terminal OR uses explicit Ending atoms.

## Common identity and diagnostics

With feature serde, GameId, query::Snapshot, RecordKind and Eligibility
serialize directly. RecordKind enum order follows the existing native stored
representation (Game, Analysis, GuidingText, NonPlayable, Inactive);
bincode discriminants are independently tested. Replace duplicate backend types with these exact
nominal identities when the meaning is equal. GameId(0) is allowed in
the common source-local contract; a backend may reject it for its own
native slot rules. Snapshot is source plus generation; CBVault sessions
and PlyByte persistent source identity have different lifetimes but one
shape. Preserve physical storage and export semantics. Stored dates
with optional year are not the same as a validated query PartialDate:
a missing year maps to a missing fact, contradictory components to
Undecodable. Do not alias incompatible types just to remove their names.

ExecutionDiagnostics is extensible; construct Default and assign measured
fields. annotation_payload_records and annotation_topology_records are
optional distinct-record counters. None is not a measured zero. Report
topology-only attachment resolution separately from board replay.

## Qualification

All predicates, including those under unreachable Boolean branches, are
checked against operation-specific capabilities before record access.
Re-run exact membership and witness oracles, both formats, analysis,
custom starts, annotation source coverage, pagination, Material and
ranked explorer performance. The CDBCUR02 wire is canonical and bounded;
CDBCUR01 is rejected. No physical database-format change is authorized.

## Coordinated integration gate

The mandatory downstream CI now selects the actual canonical CBVault and
PlyByte revisions listed in ci/downstream-pins.json. The exact current
ChessDB checkout is used directly in isolated copies of both backends.
The test checks one nominal common identity, native regressions and
independent paired annotation membership, coverage and attachment evidence.
Tag qualification requires published GigaChess 0.4.1, not the Git override.
No tag can publish while the downstream job fails.
