## 1. Recover and baseline
- [ ] 1.1 Recover exact qualified upstream and M2 branches; isolate worktrees and preserve published artifacts.
- [ ] 1.2 Generate compiler-resolved public API inventory across feature sets (functions, trait items, types, re-exports, macros), reconcile every item with preliminary TSV and record explicit keep/move/replace/private/extension rationale and callers.
- [ ] 1.3 Pin baseline correctness and native benchmarks; reproduce all relevant evidence and establish A/A noise.
## 2. Prototype and decide
- [ ] 2.1 Compile external minimal read driver, CBVault/PlyByte session lifetime and scratch prototypes; select scope/GAT based on native safety and cost.
- [ ] 2.2 Consolidate metadata/record/coverage/identity/error/cancellation types; prove serialization and existing format invariants.
- [ ] 2.3 Prototype static generic interface and optional runtime dispatch; inspect assembly, allocations and representative paired benches.
- [ ] 2.4 Define versioned capability profiles, typed extension keys, query extension validation/cursor binding, runtime discovery metadata, unknown-version handling and external implementor compatibility.
## 3. Implement canonical surface
- [ ] 3.1 Add minimal driver/open/read/session contracts and logical/batch/borrowed record interfaces.
- [ ] 3.2 Consolidate queries/count/pagination/witnesses/annotation/variation/opening/diagnostics with no duplicated public model.
- [ ] 3.3 Add bounded streams, progress, verification and optional writer/transaction/bulk exchange interfaces; preserve exact coverage/durability.
- [ ] 3.4 Audit PGN codec/export ownership and native optimized paths; no PGN intermediate; preserve strict numbering.
- [ ] 3.5 Separate stable consumer API from driver SPI, native extensions and research; document migration, MSRV, feature and semver rules.
## 4. Native adoption and independent interoperability
- [ ] 4.1 CBVault direct implementation, classic/modern fixtures, raw native extensions, CTG/archive preservation.
- [ ] 4.2 PlyByte direct implementation, native indexed/transactional paths, removal of obsolete shared_ names; retain maintenance extensions.
- [ ] 4.3 External independent driver and generic consumer compile/run, including non-dense IDs, optional capabilities, extension and unsupported cases.
- [ ] 4.4 PlyBridge direct source-to-writer adoption, BlindBase GUI/MCP same generic contracts, runtime driver selection and typed extension proof.
## 5. Qualification
- [ ] 5.1 Public conformance kit independent golden expectations, all semantic and negative cases, cancellation, bounded memory, partial commits, source preservation.
- [ ] 5.2 Complete per-operation performance matrix and raw receipts per performance-qualification.md; resolve every slowdown/inconclusive case.
- [ ] 5.3 Cross-platform correctness, format/wire/serialization compatibility, default/all features, MSRV, strict Clippy/fmt/rustdoc, registry-only package graph and standalone consumer.
- [ ] 5.4 Independent architectural review, driver guide, API reference and exact coordinated publication order; owner approval before merge/release.

## Independent-review remediation (owner-approved)

- [ ] F-03/F-04: migrate all native drivers to the split session profiles and qualify aggregate-only, header-only and borrowed-only consumers.
- [ ] F-06: complete execution crate extraction, remove experimental features and qualify registry-only minimal dependencies and native parallel performance.
- [ ] F-01/F-02/F-15/F-22: select private metadata wire codec through hot/cold physical cost experiments, preserve legacy bytes and validate full integrity.
- [ ] F-07/F-08/F-12: benchmark native key construction, bounded heap selection, prepared digest cursors and cancellation.
- [ ] F-09/F-10/F-11/F-13/F-16/F-17/F-18: finalize canonical metadata, header demand, coverage, witness and provenance semantics; repin SCIDVault.
- [ ] F-14/F-19/F-20/F-21: remove duplicate APIs/dependencies, qualify typed native transfer, discovery and diagnostics ownership.
- [ ] F-05: resolve every native regression and complete A/A/B/C/D, allocation, I/O and physical storage qualification.
- [ ] Complete application adoption and final compiler-resolved item ownership ledger.
- [ ] Focused independent re-review of every finding and exact coordinated source graph; owner acceptance.
- [ ] Transfer itshak/chessdb to forceply/chessdb, update active mentions and dependency graph, verify repository/CI/registry packaging and explicit publication guard.
