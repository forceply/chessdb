# Migration from ChessDB 0.3 to 0.4 (candidate)

ChessDB 0.4.0 advances the experimental pre-1.0 contract family (`chessdb`,
`chessdb-exec`, `chessdb-conformance`) while retaining `gigachess 0.5.1` with
default features disabled so all ForcePly libraries share a single nominal
`Board96` identity.

## Summary of contract updates

1. **Profile version `0.4.0`**:
   `SupportedProfile::experimental(...)` now advertises `Version { major: 0, minor: 4, patch: 0 }`.
   Major-zero profiles require exact minor matching (`0.4.x`); update driver
   profile tables and profile discovery assertions together with the crate
   dependency bump.
2. **Optional `PreparedOpeningExplorer` (`Profile::PreparedOpeningExplorer`)**:
   Drivers that support reusable interactive opening exploration implement
   `chessdb::read::PreparedOpeningExplorer` with an owned, snapshot-bound
   `type Prepared: PreparedOpening + Send + Sync + 'static` transferable across
   `Database::read` scopes, enforcing `OpeningPreparationLimits`
   (`max_retained_bytes`, `max_working_bytes`, `max_matches`), `ErrorKind::StaleCursor`
   on snapshot/generation changes, and `ErrorKind::CursorQueryMismatch` on
   selection/target/sort mismatches. Ordinary `OpeningExplorer` methods remain
   unchanged and incur zero preparation overhead.
3. **Demand-directed replay and checker demand**:
   `CompiledBoard` no longer requests `needs_checkers()` for `BoardAtom::Exact`.
   Only `RecordAtom::Terminal` requires final-board check state. Native decoders
   should prefer `Board::play_fast` whenever `!plan.needs_checkers()`, and drive
   `MainlineKernelState` / `MaterialExistenceState` / `ReplayState::observe_mainline_id_board`
   with `observe_board` + `advance_move` instead of copying `Option<Board>` per ply.
4. **Calendar and annotation helpers**:
   Use `CompiledDateRange::evaluate_ymd(year, month, day)` (`0` = absent component)
   for raw packed/columnar dates, and `ReplayPlan::annotation_demand()` /
   `annotation::Demand::union` to skip unneeded text or symbol payload decoding.
