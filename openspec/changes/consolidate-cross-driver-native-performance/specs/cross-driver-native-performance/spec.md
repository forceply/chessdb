## ADDED Requirements

### Requirement: Demand-directed exact-position and zero-copy mainline replay
Shared board compilation and execution primitives SHALL request check-state maintenance only for predicates that read check or legal-move termination facts, and SHALL provide zero-allocation mainline membership kernels that observe pre-move transitions and post-move boards without copying intermediate `Board` values.

#### Scenario: Exact position evaluation after fast move application
- **WHEN** a `CompiledBoard` or `ReplayPlan` contains `BoardAtom::Exact` without `RecordAtom::Terminal`
- **THEN** `needs_checkers()` SHALL be `false`, and `ExactPosition::holds` SHALL produce exact repetition identity (including pinned and discovered-check en-passant legality) on boards advanced via `Board::play_fast`.

#### Scenario: Zero-copy specialized mainline kernels
- **WHEN** a `Projection::Ids` mainline plan consists of a single `Material`, `Fragment`, or `Exact` existential, or a conjunction of `Fragment` and `Material` (directly or following a satisfied top-level metadata prefix)
- **THEN** `MainlineKernel` SHALL match exhaustive `ReplayState` truth across inclusive windows, move-numbering modes, and persistence lengths without per-record heap allocation or per-ply `Board` copies.

### Requirement: Error-preserving Boolean replay termination
`ReplayState::decided` and `ReplayState::line_exhausted` SHALL evaluate compiled Boolean structure without per-ply recursion or heap allocation and terminate mainline replay when the record's final truth, error behavior, and requested witnesses are invariant to all remaining plies.

#### Scenario: Decisive conjunction failure or disjunction success
- **WHEN** a required `All` branch becomes permanently false (hopeless material or expired window without match) or an `Ids`-only `Any` branch becomes permanently true
- **THEN** `ReplayState` SHALL report exhaustion immediately and `finish()` SHALL produce the exact same `Result<(Truth, &[Witness])>` as exhaustive full-game traversal, including left-to-right `Metadata`/`Annotation` error short-circuiting.

#### Scenario: Witness completeness under early termination
- **WHEN** `Projection::FirstWitnessPerClause` or `Projection::AllWitnesses` is requested on a matching record
- **THEN** `ReplayState` SHALL NOT terminate early while any positive existential clause can still contribute a required witness.

### Requirement: Distribution-stable raw calendar evaluation
`CompiledDateRange::evaluate_ymd` SHALL evaluate raw `(year, month, day)` components (`0` denoting absent components) with identical three-valued truth and malformed-date error classification as `evaluate_parts`, without data-dependent memoization regressions on alternating date distributions.

#### Scenario: Exact parity across leap, partial, missing, and malformed dates
- **WHEN** `CompiledDateRange::evaluate_ymd(year, month, day)` is evaluated for any combination of valid, partial, missing (`0, 0, 0`), or contradictory calendar components
- **THEN** it SHALL return the exact same `Result<Truth>` as `evaluate_parts`.

### Requirement: Owned snapshot-bound prepared opening explorer
Drivers advertising `Profile::PreparedOpeningExplorer` SHALL implement `PreparedOpeningExplorer` with an owned handle transferable across `Database::read` sessions, explicit `OpeningPreparationLimits` (`max_retained_bytes`, `max_working_bytes`, `max_matches`), independent count/statistics/ranked-page operations, bidirectional cursor compatibility with `OpeningRows`, and fail-closed `StaleCursor` / `CursorQueryMismatch` rejection.

#### Scenario: Cross-session interactive exploration and invalidation
- **WHEN** a caller prepares an opening handle in one `Database::read` scope and requests count, statistics, and multi-sort paginated rows in subsequent `Database::read` scopes
- **THEN** all results and cursors SHALL match `OpeningExplorer` without repeating game-body replay, unrelated corrupt rank/score facts SHALL NOT fail membership preparation or count, budget overflows SHALL fail atomically with `ErrorKind::ResourceLimit`, and snapshot/generation changes SHALL fail closed with `ErrorKind::StaleCursor`.
