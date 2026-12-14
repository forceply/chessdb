# WIP: Native performance knowledge transfer

## Why
Share independently measured discoveries without imposing a shared execution engine.

## What Changes
Evaluate scope-only annotation observation, demand-directed/pre-folded matching, direct scalar primitives, optional reference execution and lifecycle semantics after the current independent review.

## Capabilities
- New: cross-driver-performance-transfer

## Impact
Documentation and experiments only; do not modify the reviewed candidate, dependency versions or publish.

Status: WORK IN PROGRESS; not a release dependency. Evidence: [ScidVault 609d077](https://github.com/forceply/scidvault/blob/609d07720d64ffd145c8c6f5e4ff24432c1eb3d2/docs/qualification/native-performance-refinement.md), [independent run 48014570927](https://github.com/forceply/scidvault/actions/runs/48014570927), [comparative run 48011190082](https://github.com/forceply/scidvault/actions/runs/48011190082).

ScidVault's membership-only scope representation replaces a 24-byte target descriptor with one byte on 64-bit, preserving real paths for witness delivery. On rich 1k games, any-text 31.080→27.834 ms, absent-text 39.969→38.516 ms, mixed scopes 44.765→42.867 ms, exact parity. Demand-directed text decoding avoids work for kind-only queries. Shared date, rating facts and sort/cursor semantics work with native projections. A handle-owned prepared accelerator improves scoped queries; storage layout and invalidation remain driver concerns. No speedup is presumed to transfer.

## Traceability (ChessDB 0.4.0 reconciliation)

Shared findings promoted to `ChessDB 0.4.0` are tracked under [`consolidate-cross-driver-native-performance`](../consolidate-cross-driver-native-performance/proposal.md) (1-byte `ObservedScope`, `Demand::{NONE, union}` + `ReplayPlan::annotation_demand`, `CompiledDateRange::evaluate_ymd`, checker-free `BoardAtom::Exact`, and `PreparedOpeningExplorer`), while driver-specific physical postings, certificates, and parallel schedulers remain native to each driver.