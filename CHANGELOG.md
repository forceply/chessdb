# Changelog

## Unreleased — shared target pressure (qualification pending)

- Add typed geometric target-man attackers/defenders, minimum/exact distinct forces and explicit transparent batteries, with original semantic contribution credited to [Tulio Vianna (CBVault #32)](https://github.com/forceply/cbvault/pull/32). GigaChess remains the rules/geometry owner.
- Add separately advertised whole-record positional existence without altering finite Window or CDBCUR04 bindings for existing queries. Backend qualification remains pending; this does not advertise new support in any published driver.

## 0.5.0 — GigaChess 0.6.0, irreversible reachability epochs, and annotation query consolidation

- Upgrade core dependency to published `gigachess 0.6.0` (`default-features = false`, SHA-256 `3b09ff077ebd66cddb3a28e73fc522fce514b41f7322c371d50dd74d60deca77`).
- Integrate independently accepted execution and contributor annotation foundations (`b6749bc`):
  - Irreversible reachability epoch pruning and active-lane execution with first-hit probe.
  - Additive post-move event SPI across all special transition classes.
  - Exact move-quality notation extraction and golden annotation page conformance checks.

## 0.4.0 — Native performance recovery and prepared opening explorer (published)

- Add optional owned, snapshot-bound prepared opening exploration (`Profile::PreparedOpeningExplorer`, `read::OpeningPreparationLimits`, `read::PreparedOpening`, `read::PreparedOpeningExplorer`), reusable checked storage (`chessdb_exec::query::{PreparedOpeningRows, PreparedOpeningRowsBuilder}`), and cross-session conformance checks (`chessdb_conformance::{GoldenPreparedOpening, check_prepared_opening}`).
- Advance `SupportedProfile::experimental` standard profile revision to `0.4.0`.
- Retain GigaChess 0.5.1 with default features disabled so all ecosystem packages share one nominal `Board96` identity.

### Performance
- Eliminate bogus check-cache demand (`needs_checkers`) on `BoardAtom::Exact` (`ExactPosition::holds` and `Board::legal_en_passant` do not read cached `checkers` or Zobrist hash), allowing `play_fast` replay across exact-position and opening-explorer traversals.
- Accelerate `ExactPosition::holds` with immediate turn, pawn-bitboard, castling-right and raw en-passant rejection before inspecting remaining bitboards.
- Implement flat, non-recursive, seven-state error-preserving Boolean short-circuit evaluation in `ReplayPlan` / `ReplayState::decided` and `ReplayState::line_exhausted` (Workstream C2).
- Add zero-allocation stack-resident mainline `Projection::Ids` replay kernels (`FragmentExistence`, `ExactExistence`, `CombinedFragmentMaterial`, `MainlineKernel`) and split `observe_board` / `advance_move` APIs so native decoders never copy 96-byte `Board` snapshots per ply (Workstreams C1, C3).
- Add branch-minimal table-driven `CompiledDateRange::evaluate_ymd(year, month, day)` for packed/columnar calendar evaluation without alternating-distribution memo regressions (Workstream C4 / E15).
- Add `annotation::Demand::NONE`, `Demand::union`, and precomputed `ReplayPlan::annotation_demand` for combined payload-demand analysis (Workstream C5).

## 0.3.0 — Architectural consolidation (published)

- Separate core, optional execution and independent conformance packages.
- Predicate-specific annotation inventory capability validation.
- Independent typed errors for borrowed variation visitors.
- Move the private PlyByte lane layout out of the common public API.
- Require GigaChess 0.5.1 with default features disabled; the final release archive identity is pinned in the qualification lockfile.

### Breaking
- Canonical move action is GigaChess MoveEvent; remove duplicate move-effect structs.
- Explicit double-check demand and event facts.
- Fail-closed record, board, scope and projection capability checks; ReplayPlan takes two arguments.
- Extensible annotation and event types use constructors/defaults.
- CDBCUR04 canonical cursor encoding and extension binding; older cursor revisions are rejected.
- Static QuerySession with separate ID-page and record-evidence capabilities.
- Remove legacy PositionQuery, MetadataQuery, Tracker, ReadSearch and
  dialog-oriented metadata helpers in favor of the canonical model.
- Typed rating-pair relations, ordered ECO ranges with partial-subcode
  truth, explicit player name components, analysis/guiding-text fields
  and source-reported move counts. All required facts are preflighted.
- Canonical GameId, Snapshot, RecordKind and Eligibility optionally
  implement serde for actual native records; no duplicate identity types.
- Extensible diagnostics distinguish annotation topology and payload work.
- Remove the old backend error without context.
- Public library dependencies use compatible version ranges; locked qualification stays exact.

### Performance
- Stream Unicode folding and recomposition without an intermediate String.
- Expose typed exact-position state and direct legal en-passant identity, avoiding byte-layout parsing in native consumers.

This release line establishes the shared contract; native driver adoption and
publication have separate acceptance gates. No compatibility wrappers are promised.

## 0.2.0 — Shared native database contract (published)

- Coordinated native driver query, record, metadata and opening contracts.
- Version-matched public documentation and release archive:
  https://github.com/forceply/chessdb/releases/tag/v0.2.0.
- This historical release remains available; the 0.3 candidate does not
  promise source or cursor compatibility with it.

## 0.1.0 — Initial independent developer preview

- Extract the qualified, storage-independent native query foundation with
  preserved contributor history and MIT notices.
- Shared metadata, Material, fragment, exact-position and annotation
  predicates, Boolean evaluation and branch-local witness semantics.
- Explicit annotation inventory, borrowed records and native evidence.
- Bounded pagination, cursors and independent opening-explorer collectors.
- Move-event and sequence witness extension contracts.
- Depend on GigaChess 0.4.0; no Board96, moves2 or database-format changes.
- Independent OpenSpec, six-platform CI, package and downstream consumer gates.

This is a pre-1.0 API; backend support and future search classifications
are explicitly scoped. See docs/compatibility.md.
