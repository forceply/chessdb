# WIP: Boolean-aware mainline exhaustion

## Why
CBVault historical paired run [49011417230](https://github.com/itshak/cbvault/actions/runs/49011417230) identifies the canonical-query transition c83277a -> fdb778f as the main CLI replay regression. Both 100K seeds show ~25–33% position/combined regressions, while material-only improves. This does not establish a specific shared primitive as causal.

## What Changes
Research an optional optimization of ChessDB Exec ReplayState::line_exhausted for ID-only pure mainline conjunctions/disjunctions of existential clauses. Preserve current behavior for unsupported shapes and evidence-bearing queries. No public API change, no release dependency.

## Capabilities
- New: boolean-mainline-exhaustion-research

## Impact
ChessDB Exec only, research branch based on v0.3.0. A CBVault research arm may use the exact experimental override, but released drivers must retain approved registry dependencies until independent acceptance and a separately qualified release. Do not publish or merge as part of this proposal.

## Traceability (ChessDB 0.4.0 reconciliation)

Reconciled and superseded by [`consolidate-cross-driver-native-performance`](../consolidate-cross-driver-native-performance/proposal.md): generalized into the flat, non-recursive seven-state error-preserving Boolean evaluator in `ReplayPlan` / `ReplayState::{decided, line_exhausted}` alongside zero-copy stack-resident `MainlineKernel`s in `ChessDB Exec 0.4.0`.
