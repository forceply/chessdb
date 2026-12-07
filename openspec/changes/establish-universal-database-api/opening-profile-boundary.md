# Opening exploration versus opening books

Provisional design decision for independent review; not an API freeze.

## Ownership

The optional `chessdb::read::OpeningExplorer` profile is a **database-derived,
exact game explorer**. It has no dependency on ChessBase or on a particular
physical index. Both CBVault and PlyByte already implement native operations:

- CBVault: `crates/cbvault/src/query/native.rs`, `opening_statistics`,
  `opening_rows`, `opening_count`. Uses native headers and selected replay.
- PlyByte: `crates/plybyte-native/src/database.rs`, corresponding native
  `shared_opening_*` operations, with execution in `unified_api.rs`.
  The native indexed/root shortcuts and diagnostic paths remain driver-owned.

Neither operation requires a prebuilt opening book. They derive statistics,
first mainline occurrences and continuations from records selected by an
eligible query and source snapshot. Position identity includes variant, side
to move, castling rights and legal en passant. One selected record contributes
once at its first mainline occurrence. A terminal continuation is not a null
move. Results, missing ratings and unscored games remain explicit.

Do not require this profile on a minimal driver. Do not introduce a generic
scan fallback on a backend which has not advertised the profile. Keep counts,
statistics and ranked rows separate operations to avoid unnecessary scans,
ranking and materialization. A combined native operation can remain a native
optimization where useful. Generic applications can retain statistics across
page changes without recomputing them.

The ChessBase CTG reader (`crates/cbvault-format/src/ctg/mod.rs`) is a separate
native position-entry lookup with its own page layout, statistics block,
move annotations and recommendation flags. CTG entries do not establish the
membership of a filtered, snapshot-bound population of individual games.
Book weights and recommendations must never be substituted for exact game
counts. No fabricated record IDs, totals, ratings or cursors.

A future format-independent opening-book provider can be designed separately
after comparing CTG, Polyglot and independently authored books. It may reuse
canonical position and move types, not force the ReadSession or QuerySession
contract on book-only sources. Repertoire, engine evaluations and external
aggregate-only opening services have distinct provenance/coverage semantics.
Do not add a mandatory book interface or a new crate solely for symmetry.

## Qualification and review

The reusable golden explorer checker verifies exact independent continuation
buckets, score partitions, ratings, ordered first-occurrence rows, snapshot
identity, exact counts, and both counted and count-free pagination. It is
conformance tooling, not the production executor. An independent sparse-ID
reference engine demonstrates optional explorer adoption without the native
drivers. The reference uses reusable ChessDB collectors, with independently
specified golden results, rather than claiming those collectors have a
second independent implementation.

Native drivers must still execute the golden checks on equivalent independently
authored fixtures, including repeats, variations, transpositions, custom starts,
Chess960, terminal and null continuations, unsupported filters, cancellation,
snapshot/cursor mismatches and unavailable aggregate fields. The native
performance gate must distinguish statistics, count, first page, next page and
combined operations. Passing the reference test is not native qualification.

Independent reviewer should explicitly assess whether the full exact
OpeningExplorer profile should remain a single optional trait or be subdivided
into independently advertised count, aggregate and row capabilities; whether
operation-specific capability validation is sufficiently expressive; and whether
an aggregate-only provider is sufficiently useful to justify a future separate
profile. Preserve the exact existing semantics and native execution until the
owner approves any change. No weaker approximation may silently satisfy the
exact profile.
