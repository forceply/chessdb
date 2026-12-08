# Establish the universal ChessDB native database API

## Why
ChessDB 0.2 already defines portable query semantics and some driver traits, but CBVault and PlyByte expose different sessions, method names, errors, record retrieval, streams and opening APIs. The M2 direct-record experiment removes PGN conversion yet leaves application code dependent on driver-specific interfaces. A universal, lightweight, implementable contract will let GUIs and independent drivers interoperate without sacrificing native execution.

## What changes
- Make ChessDB authoritative for the public logical model, read/session contracts, queries, opening explorer, records, metadata, annotations, streaming, verification, cancellation, errors, capabilities, and opt-in write/import contracts.
- Consolidate duplicated shared semantics and public names; preserve concrete native storage, decoding, index planning and format-specific functionality.
- Define open driver profiles and versioned typed extensions, plus an optional runtime-discovery/dispatch boundary for GUI consumers; no mandatory wrapper, registry, serialization, dynamic dispatch or owned materialization on the native path.
- Establish a public driver conformance kit and independent third-driver proof; migrate CBVault, PlyByte, PlyBridge and BlindBase against exact coordinated candidates.
- Establish per-operation native performance equivalence gates; no accepted regression, no loss of existing search functionality or fidelity, no format migration merely for API convenience.

## Impact and boundaries
Proposed breaking ChessDB 0.3 development boundary, with coordinated unpublished CBVault and PlyByte candidates; determine downstream minor versions from actual published state before release. Earlier published artifacts immutable. No backward-compatibility shims for obsolete pre-1.0 APIs. New long-lived core should evolve additively, targeting eventual 1.0 after independent adoption. GigaChess stays the rules/Board96/moves2 authority. No mandatory CBVault/PlyByte dependency, no storage engine selection, no universal physical format, no new chess rules, no automatic external plug-in loading, no C ABI claim, no feature implementation disguised as interface support. Existing M2 projection and archive blockers remain separate.

## Evidence
Read design.md, research.md, api-decisions.md, function-inventory.tsv and performance-qualification.md. Inventory is source-level preliminary evidence; compiler-resolved public API/trait/re-export audit and exact per-operation measured equivalence are required before acceptance. This change is proposal only.

## Owner-approved independent-review revision

The 2026-12-08 independent review (F-01–F-22) and owner-approved B+
architecture supersede conflicting preliminary execution and ownership
decisions. The workspace shall contain chessdb (portable contracts and
lightweight semantic primitives), chessdb-exec (independently selectable
execution algorithms), and chessdb-conformance (development-only test
tooling). See review-remediation.md for detailed decisions, evidence and
unresolved experiments. All previous performance gates remain binding.

Before publication, transfer itshak/chessdb to the ForcePly organization
as forceply/chessdb. Update live repository metadata, CI, documentation,
git remotes and all coordinated downstream dependency references. Retain
historical provenance and immutable qualification evidence. Publication
must not occur from the old repository or before the owner accepts the
final independently reviewed candidate.
