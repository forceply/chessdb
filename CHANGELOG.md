# Changelog

## 0.3.0 — Architectural consolidation

- Separate core, optional execution and independent conformance packages.
- Predicate-specific annotation inventory capability validation.
- Independent typed errors for borrowed variation visitors.
- Move the private PlyByte lane layout out of the common public API.
- Use independently qualified GigaChess 0.4.2 with optional parallel dependencies.

### Breaking
- Canonical move action is GigaChess MoveEvent; remove duplicate move-effect structs.
- Explicit double-check demand and event facts.
- Fail-closed record, board, scope and projection capability checks; ReplayPlan takes two arguments.
- Extensible annotation and event types use constructors/defaults.
- New CDBCUR02 canonical cursor extension binding; version 1 tokens are rejected.
- Static QuerySession with separate ID-page and record-evidence capabilities.
- Remove legacy PositionQuery, MetadataQuery, Tracker, ReadSearch and
  dialog-oriented metadata helpers in favor of the canonical model.
- Typed rating-pair relations, ordered ECO ranges with partial-subcode
  truth, explicit player name components, analysis/guiding-text fields
  and source-reported move counts. All required facts are preflighted.
- Canonical GameId, Snapshot, RecordKind and Eligibility optionally
  implement serde for actual native records; no duplicate identity types.
- Extensible diagnostics distinguish annotation topology and payload work.
- Remove the old backend error without context.
- Public library dependencies use compatible version ranges; locked qualification stays exact.

### Performance
- Stream Unicode folding and recomposition without an intermediate String.

This release line establishes the shared contract; native driver adoption and
publication have separate acceptance gates. No compatibility wrappers are promised.

## 0.1.0 — Initial independent developer preview

- Extract the qualified, storage-independent native query foundation with
  preserved contributor history and MIT notices.
- Shared metadata, Material, fragment, exact-position and annotation
  predicates, Boolean evaluation and branch-local witness semantics.
- Explicit annotation inventory, borrowed records and native evidence.
- Bounded pagination, cursors and independent opening-explorer collectors.
- Move-event and sequence witness extension contracts.
- Depend on GigaChess 0.4.0; no Board96, moves2 or database-format changes.
- Independent OpenSpec, six-platform CI, package and downstream consumer gates.

This is a pre-1.0 API; backend support and future search classifications
are explicitly scoped. See docs/compatibility.md.
