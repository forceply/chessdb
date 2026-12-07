# Coordinated provisional candidate — evidence and gate status

**Not frozen; not cleared for final independent-review assignment or release.**
The owner must receive the unresolved findings, not a zero-regression claim.

## Immutable source revisions

| Repository | Candidate | Original baseline |
|---|---|---|
| ChessDB | 9fbcb16882f4b3f967b1299a9bbcb98453e3647c | 42d3ff7bec25590abb7f74a86c2137988b46e128 |
| CBVault | 01efaf3f7d1ab5dbba572ef10ecb0ffaeb87e4dc | e2106f6355895f8d6dea5d75c926db8a87d226f1 |
| PlyByte | 9fa3918f2c8de299f76d912070ef62c864dfdba5 | e5188aabbff40aedabf433ac7ce674420f8540d3 |
| PlyBridge | 864377cdca88e1449dc4c093c7fb9ac45437594c | caea864e9fcc7d4b378d088be590c8f5dd6f05bd |
| GigaChess | registry 0.4.1, d7aa8387acf9ed6e838248e6b3607b377ce652af | same |

Documentation/CI pin commits after the ChessDB source revision do not alter
Rust source. No production branch merge, publication, or version tag authorized.
BlindBase remains unadopted on this coordinated revision.

## Local validation

- ChessDB: 60 tests across unit, independent-driver and extension suites;
  all features, Rust 1.88; strict Clippy with Rust 1.97.1.
- CBVault: 34 targeted game-data and annotation tests on Rust 1.88.
- PlyByte: 4 paired consumer tests and strict all-target/all-feature Clippy
  for selected native packages on latest revision; 12 native and identity
  tests passed before final catalogue adaptation. Prior correctness CI passed
  at 800fc75. Exact latest full correctness: run 47899680328.
- PlyBridge: 15 conversion integration tests on latest pinned source.
  Desktop and isolated BlindBase evidence still outstanding.
- Rustdoc JSON compiler inventory for ChessDB on six feature modes (including
  duplicate equivalent configurations), Rust 1.88: all successful. See
  review-candidate-compiler-receipt.json and reproduce with:
  
      RUSTUP_TOOLCHAIN=1.88 python3 ci/public-api-inventory.py --manifest Cargo.toml --package chessdb --target-dir /tmp/chessdb-inventory-target --output /tmp/chessdb-inventory --powerset

  Inventory rows include aliases, trait and compiler-generated items and
  are not unique functions. Existing native reconciliation ledger is a baseline
  inventory, not final item-by-item semantic ownership closure.

## Performance evidence

Historical CBVault benchmark candidate 598dd06da5ae56ecc9617c54aca9a284558dc419,
run https://github.com/itshak/cbvault/actions/runs/47896806555.
Historical PlyByte benchmark candidate 745e215586ab59baea7ed558eda640f5aa5a8192,
run https://github.com/forceply/plybyte/actions/runs/47896800260.

Both benchmark exact original native baselines. All four historical PlyByte
jobs completed successfully with exact page parity, 16 cells per dataset,
randomized A/A2/B rounds. Completed CBVault smoke/rich jobs passed their
native comparisons; standard/scale not yet verified at evidence capture.
Historical runs are not measurements of the final source revisions.

review-performance-observations.json records the 64 paired cell medians and
exploratory 95% percentile bootstrap intervals, and CBVault smoke/rich summaries.
Ratios above 1 mean slower candidate. No multiplicity adjustment or equivalence
test is claimed. On 100k Reference, e4 rows/count/next, OR counted, NOT rows
have intervals above 1 (medians roughly 0.8–2.0% slower). These are investigation
flags, not proven reproducible regression or acceptable tolerances.
Control variance and hosted noise must be examined; no overall average can
cancel a slowdown. Other cells with intervals overlapping 1 are inconclusive,
not proof of equivalence. CBVault historical workflow has no A/A control.

Exact final native revisions dispatched:
- PlyByte: https://github.com/forceply/plybyte/actions/runs/47899867842
- CBVault: https://github.com/itshak/cbvault/actions/runs/47899869608

Both were queued at capture. Do not label them passed before inspecting results.
Remaining matrix includes C static generic/D runtime selection, cold/warm,
per-operation allocations/bytes, I/O, replay and tail timing, mutation and
durability, full direct transfer, native optimized vs shared paths, dedicated
runner repeatability, assembly/code-size review and comprehensive correctness
on exact coordinated revisions. See performance-qualification.md.

## Review gate checklist — open items

- Finish final semantic item ownership and consumer/SPI boundary audit, especially
  legacy raw metadata, PGN result/date distinctions, coverage, and naming.
- Evaluate internal owned PlyByte text header projection against borrowed
  alternatives; test allocation and semantic behavior on real populated names.
- Complete native opener/discovery examples and application migration, including
  isolated BlindBase GUI/MCP evidence. No SCID implementation or code reuse
  authorized; ChessBook remains deferred.
- Add independent long-game traversal and stronger non-ID pagination golden
  cases, native deleted identity semantics as supported, negative coverage
  fixtures, and finalize version/evolution decisions.
- Resolve all benchmark flags and missing cells; repeat controlled qualification
  on immutable source. Finish cross-platform and registry-only graph checks.
- Only then issue standalone final assignment under independent-api-review-gate.md.
  The owner must discuss and approve API design before freeze and release.

See scid-feedback-disposition.md for specific F01–F15 dispositions. This packet
is suitable for inspecting current implementation and identifying missing work;
it does not override the owner-mandated gate.

## Added independent review fixtures (December 7)

Standalone `examples/minimal_driver.rs` implements a count-free-only
read session, typed factory, sparse identities and Rc-backed immutable
source, and selects distinct concrete types at operation boundary. It
passes independent golden conformance on Rust 1.88; external package
verification now compiles this example as well as typed_query. The
independent suite also exercises a ranked page with equal ratings,
missing rating, exact count and encoded cursor resume, and actual legal
513-ply replay with the first matching position beyond ply 512. All
62 tests passed on Rust 1.88, strict all-target/all-feature Clippy on 1.97.1,
and fmt passed. No production library source changes in these additions;
the native pins still resolve against the same source contract.

See review-surface-map.md for the concrete consumer/SPI and metadata
caller audit. The remaining raw-field/coverage decisions are explicit,
not falsely marked closed. Hosted run 47899381160 passed all six
platform contract jobs, MSRV and original package job; downstream failed
on earlier pins. Exact documentation/pin checkpoint 052af3f run
47900080962 reported startup_failure. Exact downstream and benchmark
runs remain incomplete. These are review gate blockers, not a reason
to replace native paths or claim equivalence.

## Coordinated metadata checkpoint

See [metadata-ownership.md](metadata-ownership.md) for exact superseding implementation pins, codec proof, validation, native factory adoption, and [raw paired metadata evidence](metadata-performance-study/summary.json). The ranking study is recovered under performance-regression-study. Previous review gates remain open; no review-ready or publication claim.
