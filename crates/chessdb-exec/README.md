# ChessDB execution

Optional compiled metadata, board and annotation evaluation, replay
orchestration, bounded ranking and opening aggregation. Native drivers
choose individual algorithms; no dependency from the portable core to this
crate. No database engine or physical format is included.

For ChessDB 0.4, use the matching 0.4 core crate and GigaChess 0.5.1.
Native performance and downstream qualification are mandatory before adoption.
This crate is optional; it does not define a mandatory execution strategy.

## Optional contiguous mainline observer contract

A driver may select `ReplayPlan::supports_mainline_id_observer()` for the
narrowly qualified native IDs lane. It excludes branch traversal, persistence,
terminal predicates, check-cache demands and annotations. The gate establishes
query shape, not source authenticity, legality or admission. Native callers
own record identity, original start, immutable bytes, eligibility, checked
move application, cancellation and error ordering.

Observe the initial board with `observe_mainline_id_board_and_stop`. For
each subsequent validated transition use exactly one of `advance_move`
(before application) and `advance_event` (validated event, before observing
the corresponding post-board). Never combine either with the automatic
outgoing-word epoch update of `observe_native`. Observe only contiguous
mainline positions, including ply zero. Do not use fast stale checkers or hash
for coherence-dependent consumers. A stop decision is predicate exhaustion,
not permission to omit a driver's required validation. Fully validate the
suffix when required and publish only after successful validation/cancellation
checks. Witness, variation, persistence and terminal queries retain their
existing qualified path. `prefers_material_events` is a conservative
candidate-selection hint, not a performance guarantee: only use it when an
actual qualified native decoder supplies validated events at acceptable cost.
