# Stable query foundation and additive search extensions

Status: maintainer development policy for the published ChessDB 0.1
foundation. This policy does not claim that every planned search page
is implemented. The v0.1.0 registry package and release tag remain immutable.

## Pre-1.0 architectural boundary

Owner decision: before 1.0, there is no backward-compatibility obligation.
Existing consumers may remain on the previously published version. Do not
retain obsolete public APIs, duplicate query vocabularies, aliases, parallel
compatibility traits or old cursor decoders merely to support old callers.
Published versions and tags are immutable. Document intentional breaking
changes and bump the minor version. Keep the supported logical semantics
correct, deterministic and independently qualified.

Use one typed Query, canonical identities, a single evidence model and
native execution. Keep reusable chess facts in GigaChess, portable search
semantics in ChessDB, and storage/format specifics in the engines. Use
constructors and explicit extension points where they improve the real API,
not speculative abstractions. New features may cleanly replace an earlier
pre-1.0 contract. Unsupported atoms, projections, scopes and inventory
requirements must fail validation before record access, including under
negation and Boolean short circuit. Never manufacture absence from unknown
facts. Cursor bindings must be canonical, bounded, and versioned; old wire
versions may be rejected without a compatibility decoder.

## Roadmap mapping

Source: CBVault contributor PR #17, docs/search-roadmap.md at
6863e4bd041f2cbb5357a297f2b62262954b4681. The following are design
directions and qualification boundaries, not implemented capabilities.

| Page | Existing foundation | Additive work if needed |
| --- | --- | --- |
| Annotations | Annotation Predicate, scope, text/symbol/kind, Inventory, borrowed evidence, Expr | Qualify Text1/Text2 combination and blank behavior; structured detail via a new typed evidence interface; variations/deletion/start flags via appropriate metadata facts, not annotation guesses |
| Medals | Kind::Medal presence and native provenance | Verified logical medal IDs and a typed record predicate; all-selected conjunction; source-specific coverage; no guessing classic/2CBH bits or equating per-move/header medals |
| Attacks | BoardAtom, PositionSearch, Window, GigaChess geometry | Typed attack/defence counts as an additive board predicate; specify target, color, square, exact/minimum counts, pins, x-rays and occupancy |
| Manoeuvres | MoveEventRef, SequenceShape, limits, attributed step/sequence witnesses | Typed event predicates and sequence execution under a record atom; explicit masks, ordered/unordered distinct steps, mirroring, null/castling and evidence; no duplicate language |
| Tactics | GigaChess move effects, geometry, threshold SEE | Explicit versioned motif definitions as event/board predicates; engine-dependent boxes remain Unsupported |
| Strategy | Material, pawn masks, independent Exists clauses, persistence | Typed theme conditions with separate temporal witnesses and color/result rules; independent existential composition, not forced simultaneity |
| Repertoire | ExactPosition, snapshot identity, replay and occurrences | Explicit authorized immutable repertoire snapshot identity and membership predicate; no hash-only equivalence, no implicit external I/O in query |

## Delivery gate

Each new page gets a focused OpenSpec change and independent fixtures.
Qualify both native readers against one common version and verify exact
IDs, attributed evidence, cancellation, bounded resources and comparable
performance. Consumers migrate to the new version explicitly, rather than
through a compatibility layer. Public cross-repository dependencies use
compatible version ranges; locks pin the exact qualified resolution.
Unverified proprietary or engine-dependent features stay unsupported.
