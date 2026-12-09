# 0.3 contract stability and additive extensions

Status: release candidate; publication and freeze require the exact acceptance
receipts. The intended freeze applies to caller-observable semantics and
documented public Rust interfaces in the released 0.3 line, not native code
layout, private planner, index, feature-completeness claims or a binary ABI.

## Compatibility commitment

- Keep session/snapshot and local identity, typed metadata, Boolean truth,
  exact counts, pagination/order, occurrence and variation identity, errors,
  coverage and conversion-loss obligations stable.
- Do not change existing public trait requirements, signatures or established
  meanings for ordinary feature development. New optional traits, namespaced
  extensions and explicitly non-exhaustive variants are additive when their
  actual Rust and semantic compatibility has been checked.
- A new driver feature is not a reason to require a new core query variant.
  Use the typed versioned extension boundary first for native/provisional
  operations. Promote a shared predicate only after independently specified
  semantics and conformance across relevant implementations.
- Keep execution optional. No mandatory per-record virtual call, query
  materialization, shared planner, shared storage or PGN intermediary.
- 0.x remains pre-1.0: a genuine unavoidable breaking correction requires
  an explicit owner decision, documented migration and new minor version;
  do not disguise it in a patch or silently change semantics.

## Roadmap readiness and boundaries

The existing annotation vocabulary, borrowed native evidence, expression
composition and inventory capabilities cover stored annotation membership.
Native medal identities, exact critical-position codes and any unknown
physical mapping remain driver-specific until independently established.

MoveEventRef, EventDemand, EventFacts, SequenceShape and SequenceWitnessRef
provide transport/validation semantics, not a complete manoeuvre executor.
The driver controls demand-directed fact computation, sequence matching and
resource limits. GigaChess owns geometry, attack/pin/SEE and move facts.
The driver may expose a typed optional operation (ExtensionOperation) and
namespaced QueryPredicate identity; it must explicitly reject unsupported
operations or parameters before scanning. A generic RecordAtom::Extension
is not a promise every driver can execute arbitrary mixed expressions.

Before contributor handoff, test a real native move-event/sequence extension,
annotation and medal evidence, composition and capability refusal without
changing the frozen common types. Repertoire preparation can be an optional
native operation; use exact position identity, not hash equality alone.
Opaque evaluation-dependent boxes require their own semantics and evidence.

The contributor may add native algorithms, internal matcher arms and
qualified driver-specific extension schemas without coordinating a new
ChessDB release. Do not claim all proposed search pages are implemented or
all future API needs provably covered. Record unresolved requirements before
freeze; keep the ordinary built-in path free of unused extension overhead.
