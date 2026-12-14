## 1. Contract and provenance
- [x] Inspect immutable qualified PlyByte and CBVault explorer source and frozen/current ChessDB API; record revision and licensing scope.
- [ ] Review proposed optional capability, owned-vs-scoped handle, resource accounting, cancellation and snapshot behavior with all driver owners.
- [ ] Define minimal additive contract, error classification and capability discovery; no change to existing traits.
- [ ] Audit first-party reuse/provenance and dependencies; no new external source or format.

## 2. Independent conformance
- [ ] Author reference known-answer fixtures for complete first-occurrence IDs, plies, terminal/null and continuation statistics, all supported sort keys/ties/missing facts.
- [ ] Verify ordinary/prepared count, statistics and every page exactly agree, including count-only, count-free, empty/deep pages and changed sort.
- [ ] Verify cursor interchange and serialized identity, stale source/generation, changed query/target/state/inventory/projection, mutable snapshot invalidation.
- [ ] Verify independent failures: invalid rank or aggregate fact cannot affect membership count, malformed relevant replay fails, no partial result.
- [ ] Exercise budget boundaries, allocation failure policy, cancellation before/during/after build and page/aggregate, retry, drop and memory accounting.

## 3. Hosted measurements
- [x] Complete ScidVault P27 scoped diagnostic 25K/100K/1M, sparse/dense/selective metadata; retain actual prep, row capacity, drop, repeated operations, RSS and break-even (48782659958).
- [ ] Qualify full working-memory admission and owned prepared handle; the scoped row-only diagnostic is not the contract.
- [ ] Compare A/A2/B unprepared paths on rich and representative scale; reject unexplained regressions.
- [ ] Qualify equivalent opt-in implementations for PlyByte (postings/native) and CBVault (classic/modern replay), with independent controls and cross-driver parity.
- [ ] Repeat meaningful improvements on independent hosted runners/CPU models; no adoption without absolute gains and bounded resources.

## 4. Decision and release
- [ ] Keep proposal pending until independent review of conformance and performance evidence; amend or close without implementation if benefit insufficient.
- [ ] If accepted, coordinate additive profile/version and downstream pins only after owner approval; preserve all existing operations and publication gates.
