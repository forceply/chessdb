# Native backend integration

ChessDB supplies semantics and reusable native execution, not a storage
engine. A backend owns snapshot acquisition, record eligibility, native
decoding, replay, index planning, cancellation and error conversion.
It should re-export the common types, not copy them or translate them into
an independently maintained query model.

## Compile and execute

1. Build a `query::Query` with explicit eligibility, sort and projection.
2. Implement `query::Capabilities` for the selected reader. Validate
   required fields, record/board atoms, variation scope, projection, sort, annotation predicate and inventory before
   reading any record, even on an empty database.
3. Optionally compile `chessdb_exec::query::ReplayPlan::new(&query, &caps)`. Use its
   conservative metadata/material/annotation decisions and native indexes
   only when they prove the same result; possible matches need exact
   verification. Unknown facts are not proof of absence.
4. Expose borrowed `MetadataView`, `BorrowedHeader`, `BorrowedMainline` and
   `BorrowedVariations` where applicable. The optional executor supplies
   `chessdb_exec::annotation::BorrowedAnnotations`. Replay canonical
   moves2 through GigaChess. The callback lifetime is transient; copy
   only selected result evidence. Reuse native scratch buffers.
5. Use optional execution-crate page and opening collectors, or execute directly
   with native ordering and `PageRequest::prepare`. Bind cursors to the exact
   query, target (where applicable), snapshot source/generation and
   ordering. Reject mismatched or stale cursors. Keep aggregate statistics,
   ranked rows and exact counts independent where possible.

`Query::validate` checks logical construction; it does not certify that a
backend supports a predicate. `ReplayPlan::new` applies the actual
capability check. Unsupported, undecodable, missing and unknown facts
must remain distinct. Only definite Yes selects a record. A backend may
reject unsupported capabilities even when a Boolean branch would short
circuit.

## Position and temporal semantics

`ExactPosition::from_board` uses GigaChess board identity, including
variant and legal en-passant rights. Use explicit
`gigachess::fen::parse_fen_with_variant` for source formats that carry
Chess960 identity. A bare castling-free FEN cannot recover that identity.

`Window` bounds are inclusive; choose FEN or record-relative move
numbering explicitly. Initial and terminal boards are eligible according
to the window and scope. Null moves consume plies. Persistence is a run of
consecutive eligible positions in the same branch. Independent record
existentials are not simultaneous board predicates. Branch paths contain
zero-based replacement-ply and sibling-ordinal pairs; occurrence ply is
record-relative, and `next: None` denotes a terminal board.

Move-event and sequence witness contracts are transport and validation
building blocks. Use GigaChess for geometry and validated move effects;
do not implement a chess-rules engine in ChessDB. The sequence types alone
do not enable proprietary Manoeuvres, Tactical or Strategy classifiers.

## Annotation coverage

`Inventory::StoredLogical` and `Inventory::NativeSource` are different
search universes. Use `Query::with_annotation_inventory` for source-specific
claims. An incompatible reader returns Unsupported; a negative result
against logical stored annotations never establishes original-source
absence. `Scope` describes attachments, not record eligibility.

Visitors expose borrowed text, symbols, kind presence and native
provenance where available. An unresolved native attachment remains
unresolved until a verified mapper exists. Opaque native kinds may
yield Unknown for a requested kind; missing valid pointers in a complete
inventory may be definite absence. Malformed needed payloads return
typed errors. The caller must not navigate to guessed branches.

## Adding capabilities

Add a shared semantic definition only when it is storage independent,
with explicit positive/negative/unknown behavior and independent
fixtures. Each backend then qualifies its own execution, supported
scope, exact membership and evidence, cancellation and memory behavior.
Do not silently expand a capability merely because a common enum variant
exists. Prefer a single coherent current contract and borrowed static dispatch. Before 1.0 replace obsolete interfaces instead of keeping compatibility shims. See [0.2 migration](migration-v02.md).

For the first coordinated backend implementations see the exact versions
and qualification links in [compatibility.md](compatibility.md).

## Minimal independent driver

Run `cargo run -p chessdb-conformance --example minimal_driver`. The example implements
Database, Session, RecordBrowse, RecordRead and a typed DatabaseDriver factory, using
a non-Send/non-Sync Rc-backed sorted record source and no native database
dependency. It rejects counted browsing, supports sparse IDs including zero
and u64::MAX, checks snapshot-bound cursors, and passes independent golden
read conformance. A generic consumer also selects between two distinct
concrete source implementations once per operation. This demonstrates API
feasibility, not a native performance benchmark. Opening/search/writer
profiles are independently optional. Registry-only workspace package qualification must also compile this example
from the actual package archives before release.
