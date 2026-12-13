# Consolidate cross-driver native performance and prepared opening explorer (ChessDB 0.4.0)

## Why

Independent qualification across CBVault (`49000225394`, `49011417230`, `forceply_final_publication_review.md` CR-1..CR-7 and OPT-1..OPT-8), ScidVault (Phase 2 dossier E01–E16, D01–D14, P12/P13, P27 `48782659958`, P30), PlyByte, and downstream BlindBase/PlyBridge identified concrete shared bottlenecks and high-value capabilities that belong in a single coherent foundation release (`ChessDB 0.4.0`) rather than ad-hoc driver workarounds or incompatible forks:

1. **Unnecessary per-ply derived-state and board-copy overhead (Workstreams C1, C3)**:
   `BoardAtom::Exact` previously forced `needs_checkers = true` even though `ExactPosition::holds` and `gigachess::Board::legal_en_passant` (`0.5.1`) never read cached `checkers` or Zobrist hashes, and replay sinks copied 96-byte `Option<Board>` values per ply merely to pair outgoing moves with pre-move material epochs.
2. **Lack of Boolean short-circuiting and specialized stack kernels in shared replay (Workstreams C1, C2)**:
   `ReplayState::line_exhausted` waited for `.all(...)` clauses to settle even when one required `AND` branch was already expired or hopeless or an `Ids`-only `OR` branch had already matched, while common 1- and 2-clause mainline `Fragment` / `Exact` / `Fragment + Material` queries fell back from stack trackers to heap-allocated `ReplayState`.
3. **Alternating-distribution calendar memo regressions and payload demand (Workstreams C4, C5)**:
   ScidVault E15 showed 1-entry date memoization improved clustered dates (`-45%`) while regressing alternating dates (`+4.8%`); a branch-minimal table-driven `CompiledDateRange::evaluate_ymd` accelerates all distributions uniformly. Annotation multi-predicate plans benefit from precomputed `Demand::union` alongside 1-byte `ObservedScope`.
4. **Interactive opening explorer re-traversal (Workstream C6)**:
   ScidVault P27 (`9ef3e27cf2`, run `48782659958`) demonstrated 4.5–5.0x speedups on 1M-game interactive sessions, motivating an owned, transferable, snapshot-bound `PreparedOpeningExplorer` contract implemented across ScidVault, CBVault, and PlyByte and proven in BlindBase.

## What Changes

- Reconcile and supersede the exploratory proposals `research-boolean-mainline-exhaustion` (`864781efa1`), `prepare-opening-explorer` (`5e4ad2e664`), and `share-native-performance-findings` (`566e4a0063`) with explicit traceability into `ChessDB 0.4.0` (`chessdb`, `chessdb-exec`, `chessdb-conformance`), keeping `gigachess 0.5.1` (`76dab009`) unchanged to preserve a single nominal `Board96` identity.
- Add `Profile::PreparedOpeningExplorer`, `OpeningPreparationLimits`, `PreparedOpening`, and `PreparedOpeningExplorer` in `chessdb`, reusable checked `PreparedOpeningRows` / `PreparedOpeningRowsBuilder` in `chessdb-exec`, and `GoldenPreparedOpening` / `check_prepared_opening` in `chessdb-conformance`.
- Remove false `needs_checkers` demand from `BoardAtom::Exact` and optimize `ExactPosition::holds` with immediate turn, pawn-bitboard, castling-right, and raw en-passant rejection.
- Add flat, non-recursive, seven-state error-preserving Boolean replay termination in `ReplayPlan` / `ReplayState` plus stack-resident `FragmentExistence`, `ExactExistence`, `CombinedFragmentMaterial`, `MainlineKernel`, and zero-copy `observe_board` / `advance_move` replay interfaces.
- Add `CompiledDateRange::evaluate_ymd(year, month, day)` and `annotation::Demand::{NONE, union}` + `ReplayPlan::annotation_demand`.
- Advance `SupportedProfile::experimental` and workspace package versions to `0.4.0`.

## Capabilities

- New: `cross-driver-native-performance`
- Reconciles: `prepare-opening-explorer`, `research-boolean-mainline-exhaustion`, `share-native-performance-findings`

## Impact

- Breaking pre-1.0 minor bump `0.3.0` -> `0.4.0` across `chessdb`, `chessdb-exec`, and `chessdb-conformance` (`SupportedProfile::experimental` -> `0.4.0`).
- Coordinated downstream adoption in `CBVault 0.6.0`, `ScidVault 0.2.0`, `PlyByte 0.3.0`, `PlyBridge`, and `BlindBase`.
- Preserves `#![forbid(unsafe_code)]`, `rust-version = "1.88"`, MIT-only provenance, and clean-room boundaries.
