## Decisions
Canonical GigaChess move facts; no parallel move-effect types.
Explicit fail-closed scope/record/board/projection preflight, including
unreachable branches. One minimal static QuerySession; native storage
operations stay outside it. Version 2 cursor binding with ordered tagged
extensions; reject version 1, no decoder. Preserve truth, membership,
window and witness semantics. Cross-repo compatible version constraints;
exact locks. Owner requires no compatibility shims before 1.0.
The old downstream CI harness is not evidence for this breaking candidate;
restore mandatory exact paired qualification before release. Publication
requires an explicit enable variable and successful downstream job.

## Remaining decisions
Remove legacy dialog model, unify identities after semantic audit, finish
evidence construction, visitor short circuit with structural validation,
typed backend errors and native consumer migration. All require exact
cross-backend tests and independent re-review.

## Superseded policy
The earlier unarchived establish-additive-search-api proposal is withdrawn
by explicit owner decision. Its historical source remains in Git at
92cba1388f4c5f1b94a3c05b7eab4b7b56cccbbf; it is not an active requirement.
