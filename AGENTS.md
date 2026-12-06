# ChessDB — engineering instructions

ChessDB is the neutral MIT-licensed shared query foundation for CBVault,
PlyByte and third-party chess database engines. Depend on GigaChess for
rules, Board96, moves2, geometry and SEE. Never depend on a concrete
database backend in the library. Do not create a competing query model,
database format, chess rules engine or application adapter here.

## Workflow

- Use OpenSpec for semantic/API changes: proposal, design, Given/When/Then
  specs and verifiable tasks. Prefix commits with the change ID in brackets.
- Keep one canonical implementation of common semantics. Prefer borrowed
  views, static dispatch, bounded memory, exact results and cancellation.
- Test independent membership/occurrence oracles and special-move,
  Chess960, null, variation, coverage and negation edge cases. Never
  approximate unsupported semantics. Preserve source attribution.
- Run fmt, strict Clippy, tests for default and all features, rustdoc,
  package verification and cross-backend CI. No private or licensed
  datasets in public CI. Record exact versions and receipts.
- Coordinate changes with both consumers. Publish only on an explicitly
  accepted, version-matching release tag after all qualification gates.
  Never publish from ordinary pushes or pull requests. Keep secrets out of
  source, logs and artifacts.

For every search extension, follow docs/search-extension-policy.md; preserve
existing source compatibility and logical/cursor semantics. New pages are
additive and capability-gated, not a new competing query API.
