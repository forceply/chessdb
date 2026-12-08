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
