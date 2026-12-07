# Canonical metadata candidate — ownership and evidence

## Coordinated immutable implementation revisions

- ChessDB: 70f528d73adfdee8049fe2f9aad70cf846e895ed
- CBVault: 439d0a3e422f3be4e8b1b4ff125892745463c76e
- PlyByte: c3d37eb6f258fc39ead1e5abbe024f06b70881ee
- PlyBridge: 408d021e2ccb7d9d797e4d6138079cafafac42f8
- GigaChess: registry 0.4.1; no chess-rule changes.

All implementation revisions are on isolated branches. No production release,
merge, tag or database rewrite is authorized by this checkpoint.

## Model

ChessDB owns the actual nominal metadata types: PartialDate, EcoCode, Score,
TimeControl, TimeControls, Fact, Field, TextField, NumberField and MetadataView.
The query module reexports these same identities, not parallel definitions.
A logical PlayableRecord implements MetadataView; a native driver can instead
read the exact fields from a mapped or compact header. No required owned game,
JSON serialization, callback erasure, or PGN step in a native query.

PartialDate uses a compact six-byte layout with a zero year sentinel and
optional month/day. Valid query bounds require a known year and calendar-valid
components. Missing dates and invalid dates remain distinct via date_fact.
Custom serde preserves the old valid logical-header Option<u16> year encoding;
an old invalid Some(0) is rejected explicitly. The first implementation used
Option<u16> in the hot query type; paired benchmarks showed a regression and
the compact representation replaced it.

The portable RecordAttributes now stores semantic score/ECO/time-control
facts, not ChessBase numeric codes. Score::Unknown remains a historical enum
discriminant; Fact::Value(Unknown) is invalid in canonical records. Header's
five-way GameResult remains the constrained movetext/legacy-header
projection, not an independent authority; validate_playable checks consistency.
BothLost maps to Unknown in that projection. Removing the legacy result
projection entirely is a reviewer question, requiring a separate codec
migration and downstream qualification.

The old RecordFacts owned research projection is now owned by PlyByte-index,
not a second common consumer type.

## Provenance and storage

SourceProvenance has a namespace, schema, revision, optional original
source-local record ID and bounded opaque bytes. Static ProvenanceSchema
is compile-time validated; inline payloads up to 24 bytes need no heap
allocation. Dynamic schema and larger payload paths are supported; source
record IDs are not globally unique and this legacy information does not
contain an original snapshot identity. No central registry or per-record
dynamic dispatch is required.

CBVault owns io.github.itshak.cbvault / record-facts / revision 1: 13 bytes,
mask bits 0..3 denote source game ID, result byte, ECO u16 and event flags.
Offsets: mask 0, game ID little-endian 1..9, result 9, ECO little-endian
10..12, flags 12. Absent bytes zero. Original slot is a separate source ID.
No generic ChessDB evaluator interprets these bytes. Native coverage still
reports omissions; this is not complete ChessBase roundtrip support.

PlyByte's private stored_metadata.rs owns the historical fact-row wire codec.
It preserves original field order and old score discriminants, and borrows
fields when hashing idempotent mutation requests. Golden old-source fixtures
prove identical bytes and original mutation digest. Thirty combinations of
legacy game/analysis ECO raw and structured columns roundtrip exactly.
Exceptional independently stored ECO tuples use the PlyByte namespace
legacy-record-facts schema (17 bytes: original 13-byte layout plus tuple
presence byte and little-endian code/sub), so no raw field is fabricated.
No new physical format or rewritten existing row.

Existing PlyByte rows cannot encode arbitrary independent provenance or
every new semantic fact. The writer rejects unrepresentable data instead
of silently discarding it. A versioned extension of the storage codec,
and preflight discovery of exactly representable metadata, remain decisions
for review/implementation. Existing native/owned parity for malformed
legacy ECO and non-game metadata needs broader explicit conformance.
Do not claim full cross-driver losslessness.

PlyBridge accounts for lost semantic fields and an opaque provenance block
when an explicit lossy PGN projection is permitted. Strict projection
continues to reject unrepresentable native facts. Its verification digest
schema changes to plybridge-logical-v2-sha256 (canonical logical JSON
digest only, not a storage or transfer wire format).

## Callers and tests

CBVault logical.rs uses the same native scalar decoder as the query view,
and transfers already-owned entity strings rather than cloning them.
CBVault DatabaseFactory opens existing sources read-only through the
common typed contract. PlyByte DatabaseFactory opens existing sources
with explicit native and read-only options; create remains separate.
Independent tests open both drivers and verify a read-only reopened
PlyByte snapshot, plus direct tree/annotation transfer.

Common: 70 all-feature tests on Rust 1.88 and strict Clippy 1.97.1 passed.
CBVault: 34 targeted query/annotation tests passed at final revision.
PlyByte: 24 native unit tests (including old wire and idempotency digest),
11 canonical and 26 native preview tests (latter two at earlier metadata
checkpoint), strict selected all-target/all-feature Clippy, five paired
consumer tests passed at coordinated pin.
PlyBridge: 15 conversion tests passed at coordinated pin; earlier strict
conversion Clippy passed. GUI/MCP adoption is not established by these tests.

Golden digest: 3f193ad6afc9f129d9855b15fd22aec2704a921c000468670c1a83734b403f9b.
See PlyByte crates/plybyte-native/src/testdata for original bytes and generator.

## Performance and review status

See metadata-performance-study/summary.json and compressed unmodified
reports; exact native baseline CBVault 42a131ad0b3471a8b52481f975e86214a5ba8dae.
Thirty randomized paired repetitions with A/A controls, both native formats,
three public corpus tiers, identical fingerprints. Latest run 47936066261
completed successfully as a workflow, NOT a zero-regression gate.
Standard metadata score/date and owned reads have paired medians within
0.31% of baseline. Remaining flags include standard modern random-moves
+2.34% (95% CI +1.74% to +3.63%), rich classic owned +0.90%
(+0.50% to +2.15%), and rich modern score +1.62% (+0.25% to +2.54%).
No attribution to code generation or hosted noise is established.
Native allocation counts are generally unchanged; owned-path allocation
measurements are absent, not passes. Reproduce remaining flags on a
quiet dedicated runner, isolate native-only code generation, and qualify
full generic/runtime paths and metadata equality, not just fingerprints.

PlyByte paired opening workflow 47936704570 was dispatched using the same
rank-qualified baseline, with only exact date-constructor and lint-equivalent
fixture source substitutions; verify actual result before marking passed.
Latest coordinated downstream/platform CI, final compiler-item ownership
audit, BlindBase adoption, complete operation-level performance and reviewer
discussion remain open. This candidate is an implementation checkpoint;
the independent review gate is NOT yet satisfied.
