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

## Continued implementation checkpoint (2026-12-07)

The native session and stream contracts are now implemented, not only proposed.
Exact coordinated code revisions (all on implementation/establish-universal-database-api):

- ChessDB 7b21a5a81cf69c9674dc35624e0c33536bf13b84: scoped GAT read database/session,
  independent optional count/opening/stream profiles, classified errors,
  portable projection summaries and catalogue, reusable golden-read conformance.
- CBVault d9d231502c0e62e15a14c77945b2f8c702aeadd6: immutable-by-contract session,
  native owned reader scratch, separate native query errors, direct native
  stream and coverage receipt.
- PlyByte 2e20d3aa7d2e5a8d775296625af2e74e0a2dcccd: MVCC session and native
  page/count/opening/stream adoption, sparse source-local IDs and exact
  cursor failure classification. Native streaming all playable records
  retains the original visitor path; filtered streams inspect record kind
  before materializing selected bodies. The existing physical layout and
  LMDB runtime were not changed.
- PlyBridge ad5c1a51c019b09481bc4bafcb6e159558d01d78: generic native stream
  consumption over both engines, no PGN intermediate, full native catalogue
  and omission accounting retained. Boxed desktop inspection completion
  payload to fix enum-size lint at the GUI operation boundary (not per record).

Local verification on Linux x86-64:
ChessDB Rust 1.88 all features 51 tests, strict all-targets/all-features Clippy;
CBVault Rust 1.97.1 query_annotations_shared 12 tests and strict library Clippy;
PlyByte Rust 1.88 canonical_native 10 tests, independent paired annotation_pair
and direct_native 4 tests; PlyBridge Rust 1.97.1 conversion 15 tests and strict
all-targets conversion Clippy. Independent driver uses IDs 0, 19, u64::MAX;
read conformance checks complete expected records, exact counts, page size,
cursor termination, inventory and cancellation. Native pair additionally
checks generic streams, empty analysis selection, unsupported guiding text
and visitor-error termination. The public conformance kit is presently a
read-profile subset, not complete coverage of all optional profiles.

The exact Git-pinned dependency graph resolves one ChessDB and GigaChess
0.4.1 in both native workspaces and the external paired consumer. The
updated downstream qualification script checks the current common checkout
against the exact new driver revisions and includes both paired test targets;
the resolution-only check passed. This is not a registry-only release proof.

Hosted baseline inventory run 47877566730 succeeded for all eight packages.
All raw artifacts were downloaded and retained in
/home/debian/worktrees/chessdb-universal-baseline/hosted-inventory.
The native baseline reconciliation script checks each original source hash,
profile receipt and raw rustdoc hash. It reconciles all 1,233 native
preliminary rows: CBVault 864 resolved, 7 not resolved, 6 absent from the
clean baseline; PlyByte 305 resolved, 49 not resolved, 2 changed source.
Together with 173 previously reconciled common entries, 1,342 of 1,406
lexical entries have exact compiler evidence. The 56 unresolved rows need
visibility/feature review; the eight absent/changed rows need recovered
candidate inventory. The final disposition and caller audit is still open.

Prior hosted CBVault run 47881956096 passed at c22f500 (before stream).
PlyByte run 47882354177 failed on an old generic Invalid assertion for a
cursor mismatch. The regression was corrected to assert CursorQueryMismatch
and the full canonical_native test target passed locally. Latest coordinated
runs: CBVault 47883997859, PlyByte 47884111232, PlyBridge correctness
47884384023 and product 47884383944. These were not yet complete when
recorded. Earlier PlyBridge extended desktop validation failed to establish
its initial workspace; boxing the inspection result addresses the Clippy
failure but does not establish desktop accessibility qualification.

No qualified performance comparisons are claimed. A/A controls, all A/B/C/D
performance cells, complete API ownership, canonical header/borrowed
application contracts, optional typed extensions and query cursor binding,
runtime discovery, generic writer/transaction contracts, complete
conformance, PGN ownership, BlindBase adoption and registry-only publication
qualification remain open. The umbrella task list remains unchecked.
