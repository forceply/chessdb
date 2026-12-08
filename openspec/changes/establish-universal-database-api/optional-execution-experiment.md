# Optional generic execution experiment

The reference-execution feature gates generic record-level expression
compilation/evaluation, replay orchestration and the generic opening
collector. It is on by default in this experimental checkpoint only to
keep existing native clients building while qualification proceeds.
No final default-feature decision has been made.

The following remain available without default features:
- Record, metadata, lifecycle, provenance and extension contracts.
- Query construction, capability preflight, exact cursor binding.
- Independent calendar and scalar metadata primitives.
- Board/fragment/material matchers, move labels, temporal semantics.
- Read, write, header, event and conformance interfaces.
- Bounded ranking, already-ordered page validation, aggregate primitives.

The independent BTreeMap driver implements opening exploration itself
using board replay and individual aggregate/ranking primitives. It
passes the same golden fixtures with and without reference-execution,
including sparse identities and a position after ply 512. Its
supported selection is intentionally limited to an unconditional query;
it rejects other selections rather than claiming generic support.

Local Rust 1.88 tests: 77 full, 54 no-default, 57 no-default+serde.
Strict Rust 1.97.1 Clippy: full and no-default pass.

This establishes compile-time independence, not a performance benefit.
Cargo features are additive across a dependency graph and fat LTO can
still alter native code layout. A separate crate may be necessary,
but is not authorized for adoption by this experiment alone. Drivers
must retain their best qualified native paths. Do not accept an
otherwise reproducible regression merely because layout controls exhibit
variation. No public feature/default freeze until external review.

Native date-page qualification 47947791480: initial completed tiers
show large date-query improvements, but random retrieval regressions
remain. A source-identical dependency revision control (ChessDB
243a672, CBVault 1b36e5a, workflow 47949311698) compares same-binary A/A,
separately rebuilt identical source, and the changed candidate under
three LTO profiles. Exact source-tree identity is checked before build.

## Completed native measurements

CBVault native date page (1c8d3a3, run 47947791480): all four tiers
completed with exact fingerprints. Median paired latency changes, in
smoke/rich/standard/scale order:
- Classic date: -76.99%, -76.59%, -61.23%, -79.33%.
- Modern date: -56.73%, -58.62%, -47.67%, -66.17%.
- Classic random moves: +2.60%, +1.32%, +0.41%, +1.37%.
- Modern random moves: +4.45%, +0.50%, +1.39%, +2.16%.

The specialization is promising but the combined candidate is NOT
accepted. These comparisons use rank-qualified CBVault 42a131a.

Source-identical link controls (47949311698) all six jobs completed.
A and C have byte-identical tracked source, only the ChessDB Git pin
changes from 6e4628f to the empty commit 243a672. A2 repeats the same
binary; B is the changed candidate. In standard fat LTO:
- Classic complete worker: A2 +0.05%, C +2.28%, B +1.86%.
- Modern complete worker: A2 -0.04%, C +2.15%, B +1.30%.
- Classic isolated decoder: C -0.11%, B -0.53%.
- Modern isolated decoder: C +0.02%, B -3.44%.
Thin and non-LTO controls also exhibit identity-sensitive changes.
This establishes sensitivity to the build identity, not a proven
microarchitectural mechanism or a blanket excuse for slower products.

ScidVault experiment da8bec74b4002a63351781519f3a72dc86c68748
compared full/minimal ChessDB feature sets with the same native consumer
source on the public SCID test fixture (1,339 records, 981 matches).
30 randomized A/A and A/B pairs, zero measured allocations.
Minimal raw scan -0.12% (CI -0.30..+0.11%); borrowed view +4.62%
(CI +4.47..+4.99%). Both binaries exactly 407,760 bytes.
Main functions have 1,447 identical normalized instructions and 7,033
bytes length, but different addresses relative to 64-byte boundaries.
No default-feature change is justified by these performance results.

## Qualification policy refinement

Preserve both the same-binary A/A and independent source-identical
rebuild controls. Distinguish semantic execution overhead, compiler
and linker changes, and environmental variation. Use multiple layout
controls when a native operation changes without source changes.
Inspect per-call timing, generated code, allocation, I/O and work counts
before attributing a difference to the semantic abstraction. Do not
select an accidental favorable binary alignment or tune against one
corpus. Keep reproducible regressions open; neither a matched control
nor a speedup elsewhere automatically qualifies a final linked product.
A separate core/execution crate remains an experimental option, not
a required architectural decision. Prove practical need before adding it.
