# Implementation checkpoint: recovery and compiler audit

This is a development checkpoint, **not a qualified ChessDB 0.3 release candidate**.
No final signature, native performance, or release gate is accepted.

## Source recovery

- Published ChessDB 0.2.0: 42d3ff7bec25590abb7f74a86c2137988b46e128.
- Proposal: 2ec6cbd3d61c6aab81bbffdf281bf7ccb6a8a69f.
- Direct CBVault baseline: e2106f6355895f8d6dea5d75c926db8a87d226f1.
- Direct PlyByte baseline: e5188aabbff40aedabf433ac7ce674420f8540d3.
- PlyBridge direct candidate: caea864e9fcc7d4b378d088be590c8f5dd6f05bd.
- GigaChess 0.4.1 remains the sole chess rules dependency.
- CBVault direct baseline CI 47854891890 and PlyByte correctness CI 47857730296
  returned success at their pinned revisions. PlyBridge desktop CI
  47858067154 returned failure at its pinned revision.
- Preserved the four original dirty shared-logical-record-api experiments;
  applied their patches and untracked sources to separate implementation
  worktrees. The inherited 0.2.1 development version is not a release target.

## Fresh local correctness evidence

Linux x86-64, Rust 1.88.0: published ChessDB, all features, 47 tests passed.
Recovered logical record model, all features, 48 tests passed.
Rust 1.97.1: CBVault query_annotations_shared, 11 tests passed, including
direct owned logical record retrieval from generated classic and modern
ChessBase fixtures. The modern fixture encoded absent localized entities
as zero (a valid entity index). Corrected fixture references to -1; no
production validation change. These are preliminary local results, not
cross-platform or large-corpus qualification.

Commands: cargo test --locked --offline --all-features (ChessDB);
cargo test --locked --offline -p cbvault --test query_annotations_shared
(CBVault coordinated worktree). Rustfmt and strict OpenSpec validation
passed in ChessDB. No native performance experiment has been accepted.

## Compiler audit evidence

The audit tool captures raw rustdoc JSON, resolved reachable paths, aliases,
fields/variants, associated items (including GATs), impls and signatures
across feature combinations. Rustdoc's unstable JSON is used only as
qualification tooling, not a library dependency. Receipts in this directory
identify the toolchain, lockfile and raw hashes. Both published and recovered
ChessDB compiled all six explicit feature profiles. All 13 ChessDB source
hashes matched the proposal's inventory manifest; all 173 preliminary
ChessDB function rows reconcile to compiler-visible paths. The normalized
row counts include alias paths and auto/blanket/derived implementations, and
are not a count of distinct source functions.

The hosted baseline inventory workflow captures exact unmodified public
native revisions. Compiler IDs are snapshot-local; ownership decisions must
still be made manually by semantic identity and source/call-site evidence.
The remaining CBVault/PlyByte symbol reconciliation, feature/target-specific
verification, caller inventory and final disposition ledger are open.

## Gates still open

The per-operation randomized A/A and native A/B/C/D matrix, full direct
conversion fidelity, independent driver, final API/SPI and optional profiles,
downstream application migration, complete platform and registry-only
qualification are all open. The task list deliberately remains unchecked.
Do not publish, tag, merge, or describe this checkpoint as performance-neutral.
