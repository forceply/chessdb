# Design — Cross-Driver Native Performance & Prepared Opening Explorer (0.4.0)

## 1. Architectural Ownership Matrix (OPT-1..OPT-8 and C1..C8)

| Item | Origin | Architectural Owner | Decision |
| --- | --- | --- | --- |
| C1 / OPT-1 | CBVault `49011417230`, ChessDB `864781efa1` | `chessdb-exec` + `cbvault` | Shared flat 7-state Boolean short-circuiting + stack `MainlineKernel`s + zero-copy `observe_board`/`advance_move`; native pure-board header bypass in `cbvault`. |
| C3 | Cross-driver audit | `chessdb` + `chessdb-exec` + drivers | `BoardAtom::Exact` does not set `needs_checkers`; `ExactPosition::holds` checks turn & pawn bitboards first; drivers use `play_fast` unless `Terminal` / SAN check suffix requires `checkers`. |
| C4 / OPT-2, OPT-3 | CBVault F-04 / CR-6 | `cbvault` (+ `chessdb` scalar helpers) | Dense folded entity slots, precomputed `EntityIdSet` bitmaps, and raw `.cbh`/`.2cbh` scalar batch evaluation remain native to `cbvault` (`names.rs`, `native.rs`). |
| C4 / E15 | ScidVault `1a2d3b3194` | `chessdb` + `scidvault` | Reject 1-entry alternating-regressing memo; implement branch-minimal `CompiledDateRange::evaluate_ymd` in `chessdb::metadata::calendar` and direct packed-date extraction in drivers. |
| C5 | ScidVault `609d077` | `chessdb` + `chessdb-exec` | Retain 1-byte `ObservedScope` and add `Demand::NONE` / `Demand::union` / `ReplayPlan::annotation_demand`. |
| C6 / P27 | ChessDB `5e4ad2e664`, ScidVault `9ef3e27cf2` | `chessdb` + `chessdb-exec` + `chessdb-conformance` + all 3 drivers + `blindbase` | Owned transferable `PreparedOpeningExplorer` (`Send + Sync + 'static`), explicit `OpeningPreparationLimits`, driver-chosen associated `Prepared` type, reusable `PreparedOpeningRows`. |
| C7 | ScidVault Phase 2 / E06 / P12 / P30 | `scidvault` (branch off `19c2f231`) | Keep `gigachess 0.5.1` unchanged (rejecting global LTO layout perturbation from E06); track piece `Role` directly in `scidvault::codec::PieceLists`, fix 200 B/ply `parent` copy and `MoveEvent` overhead, use `play_fast`. |
| C8 / OPT-4..OPT-8 | CBVault review §10 | `cbvault` (`gigachess 0.5.1` already ships OPT-6 per-candidate SAN) | Native `walk_from_board`, reusable variation scratch, stack `decode_v2_start`, zero `before` copy & O(1) piece slot update in `.cbh`, stack `[u8; 24]` PGN move token write, 64-bit word-wise CTG `key_hash` + `play_fast`, variation-free `.2cbh` mainline fast path. |

## 2. Flat Seven-State Error-Preserving Boolean Replay Termination (Workstream C2)

`Expr::evaluate` evaluates `All` and `Any` left-to-right with Kleene three-valued truth and immediate short-circuiting (`Truth::No` in `All`, `Truth::Yes` in `Any`), propagating `Err` only from reached leaves. During board replay (before `ReplayState::finish` evaluates `Metadata` and `Annotation` leaves), each subexpression is compiled once into a flat post-order `Vec<BoolInstr>` operating on a 40-byte stack buffer (`[u8; 40]`, bounded by `Expr::validate`'s `depth <= 32`) over seven monotonic abstract states:

- `YES`, `NO`: constant `Ok(Truth::Yes)` / `Ok(Truth::No)` across all remaining board continuations.
- `YES_ERR`, `NO_ERR`: constant `Result<Truth>` (independent of remaining board replay), and if `Ok`, guaranteed `Yes` / `No`.
- `EXT_CONST`: constant `Metadata`/`Annotation` outcome (independent of remaining board replay).
- `PEND_PURE`: pure `Exists`/`Terminal` outcome (`Ok(Yes)` or `Ok(No)`), still dependent on remaining replay.
- `UNSETTLED`: general unsettled subexpression.

When the root state reaches `NO` or `NO_ERR` (and `!terminal || ending.is_some()`), the record cannot be selected (`Truth::Yes` is impossible and `finish()`'s `Result<Truth>` is already invariant to all remaining plies), so replay terminates immediately even for witness projections (since unselected records return empty witnesses). When the root state reaches `YES`, `YES_ERR`, or `EXT_CONST`, `Projection::Ids` terminates immediately, while witness projections terminate once all positive existential clauses have settled their required witnesses.

## 3. Owned Transferable Prepared Opening Explorer (Workstream C6)

`Database::read` scopes borrow `&Self::Session<'_>` only for the closure body, and interactive applications (`BlindBase`) execute separate `db.read(...)` calls across user actions (initial stats, pagination, sort changes). Therefore `PreparedOpeningExplorer::Prepared` is owned (`PreparedOpening + Send + Sync + 'static`), binding `(Snapshot, selection_with_sort_id, ExactPosition)`.

- **Atomic resource accounting**: `OpeningPreparationLimits { max_retained_bytes, max_working_bytes, max_matches }` rejects overflows with `ErrorKind::ResourceLimit` before or during construction (charging peak `old_bytes + new_bytes` reallocation coexistence against `max_working_bytes` via `Vec::try_reserve_exact`), discarding provisional state on failure or cancellation.
- **Fault isolation**: `prepare_opening` normalizes `query` to `Sort::Id` before capability validation and never decodes `Score` or sort fields; corrupt unrelated fields fail only `prepared_opening_statistics` or `prepared_opening_rows` with a sort referencing that field.
- **Invalidation and cursor parity**: Every subsequent operation requires `&Session` and checks cancellation and `prepared.snapshot() == session.snapshot()` (`ErrorKind::StaleCursor`), while `prepared_opening_rows` also verifies normalized selection and target (`ErrorKind::CursorQueryMismatch`) and produces cursors interchangeable with `OpeningRows::opening_rows`.
