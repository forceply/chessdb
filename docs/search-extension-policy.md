# Stable query foundation and additive search extensions

Status: maintainer development policy for the published ChessDB 0.1
foundation. This policy does not claim that every planned search page
is implemented. The v0.1.0 registry package and release tag remain immutable.

## Compatibility boundary

Consumers construct one typed Query from RecordAtom and BoardAtom,
compose with Expr, use explicit Eligibility, Window, Persistence and
VariationScope, compile with ReplayPlan and check actual backend
Capabilities. Snapshot, cursor binding, three-valued truth, attributed
occurrences and annotation inventory retain their published meanings.
Native backend adapters and existing public re-exports remain supported.
Neither backend introduces a parallel public search expression or matcher.
CLI/UI search pages are adapters to the common model.

New features may require a new ChessDB release, but must not require
existing callers to rewrite valid queries. Preserve existing constructors,
public struct fields and signatures, default behavior, exact results,
and cursor encodings for old predicates. Do not add required fields to
public struct literals or required methods to existing public traits.
Prefer new typed structures with constructors, new modules, optional
methods/default implementations, and additive variants only in enums
already marked non_exhaustive. Exhaustive AnnotationRef/Value/Attachment,
MoveEventRef and EventDemand/Facts shapes require parallel opt-in evidence
or demand interfaces, not new mandatory fields or new exhaustive variants.
Do not break these types merely to expose additional detail.

A new predicate is never silently accepted by an old or incapable
reader. New query atoms must include precise validation, capability
checks before execution, explicit unknown/error semantics, bounded
execution and canonical cursor bindings. Use fresh discriminants, preserve
all existing bindings, and test mixed Boolean/negated expressions,
eligibility, empty databases, windows, branch paths and witnesses.
An old backend must reject an unsupported new capability rather than
return a false negative. Release both consumers against one exact
ChessDB and GigaChess identity before enabling the new predicate.
Do not implement a generic opaque string/JSON extension mechanism that
bypasses validation or nominal typing.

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
Before a common change, review the existing types and backend capability
boundaries; only add what the measured semantics require. Publish a
compatible ChessDB revision first if a shared addition is required,
then update the exact dependency in CBVault and PlyByte in coordination.
Qualify both native readers and old query callers, including exact IDs,
evidence, cursor compatibility, cancellation, allocation/resource limits
and equivalent hot-path benchmarks. Document deliberate differences from
ChessBase; unsupported or engine-dependent features stay unsupported.

No need to delay 0.5.0/0.3.0 for unqualified future classifiers. Existing
API and physical storage behavior are the baseline; later typed additions
are permitted, redesign is not part of the next contributor PRs.
