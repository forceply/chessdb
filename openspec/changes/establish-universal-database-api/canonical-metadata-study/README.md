# Canonical metadata, coverage and native exchange study

## Source identity and policy

Exact revisions in receipt.json. ScidVault's b4536d7 review and owner
feedback require three distinct responsibilities: driver-owned physical
storage, borrowed logical facts/interchange, and explicit owned logical
records. This is binding on the remediation. Never force native execution
through owned records or generic expression evaluation. No PGN intermediate.
Existing production dependencies and physical codecs remain unchanged.
Independent SCID3/4 qualification run 48030459862 succeeded.

## Canonical query experiment

64a310f removes NumberField WhiteElo/BlackElo/ReportedMainlineMoves
and RecordAttributes.moves. Rating(side,kind) is the sole query authority;
exact MainlinePlies differs from typed ReportedCount(unit, precision).
AwardMethod has independent projection/predicate/preflight and cursor
binding. CDBCUR04 explicitly rejects previous cursor tokens. No compatibility
alias. 89 tests and strict Clippy passed. 44928d0 adds header::Request with
indexed-only default and explicit AllowBodyDerived policy; preflights all
requested facts and batch limits, preserves native/visitor error domains,
order, duplicates and first-error stopping. Two independent tests pass.
00b0709 retains Header as sole ordinary Elo authority using Fact<u32>,
preserves range and uncertainty, removes u16 truncation. 92 tests and
strict Clippy passed. 8b05986 adds two sparse-rating tests (94 tests total).

Ranking study compares A=646e954, B=64a310f on 100k generated records,
30 randomized A/A2/B blocks, eight timed scans after two warmups. Existing
oracle verifies membership, count, ordering, cursor resume and row payload.
Actual compiled Elo predicate tested against an independent threshold count.
First harness invocation failed because Caps lacked record_atom support;
corrected before collecting timing data.
Generic facade: six positive flags, e.g. first ID +5.52%, next ID +5.07%,
first explorer +2.18%, next explorer +1.64%, ID 1000 +2.22%, count-only
ID +8.62%; count-only explorer -17.92%. Do not compensate flags.
Direct study compares the same preselected native rank keys and mode-free
count on both revisions, plus old generic G. Eight of nine median ratios
favor B; explorer-next 1000 +1.25% with interval including parity. Actual
compiled filter -1.08%; small ID first -3.83%, next -5.28%; small explorer
first -2.50%, next -1.96%; ID count -7.91%, explorer count -7.72%.
These show viable native paths, not causal attribution of all generic
regressions. No native performance acceptance for this API revision.

## Owned layouts

A=current baseline boxed full supplement. I=previous rejected universal
inline scalar prototype; C=00b0709 canonical cleanup, old supplement;
D=8b05986 compact optional scalar box with optional rare-details box.
All 100k synthetic workloads independently validate a digest of facts.
Instrumented System allocator measures requested allocation bytes and
calls separately from timing; not peak RSS. 15 randomized blocks per
cell, three timed scans after one warmup, paired bootstrap intervals.
The five-arm repeat uses exact previously built A/C/I binaries and D.
C alone preserves 672-byte record, shrinks attributes 328->320, but
scalar clone +13.13% in first separate run; repeat +2.57%, not accepted
as a proven causal regression or resolved. D preserves 672 bytes,
reduces supplemental allocation from 136 to 48 bytes; bare bulk keeps
67.2 MB vs 71.2 MB for I. Scalar bulk 80.8->72.0 MB, -16.80%; stream
13.6->4.8 MB, -11.43%; clone -15.26%; scan -4.90% inconclusive.
Rare bulk 91.8->85.8 MB, -13.68%, but allocation count rises 175001
->200001; rare clone -7.00%. Bare stream +5.62% [1.0016,1.2707];
bare bulk +0.72%, clone +0.31% inconclusive, scan -7.50%.
No promotion; fix bare flag and rare allocation count independently.
Consider a tagged optional one-box scalar/rich layout that avoids
two outer boxes, while measuring actual record size and all profiles.
No physical PlyByte codec must serialize these Rust structs.

## Rating coverage

D uses private 30-kind logical bit mapping (six systems x five categories);
ordinary Elo is excluded from the supplemental set. Separate supported
and undecodable masks; sorted sparse known values only. Set Missing
or Undecodable does not insert a value entry; unsupported clears
coverage. Reject zero and duplicate ordinary Elo. Unknown source code
can be represented by undecodable facts for all supported kinds while
retaining raw provenance. This is a portable owned representation,
not a native packed-field guarantee. Future kinds may require revisiting
the private mask. Tests cover SCID seven kinds, unsupported kind, all
undecodable, state replacement, canonical order and serde. Need qualified
enumeration/interchange of coverage and full deserialization validation.

## Native SCID diagnostic

Recover b4536d7's codec.rs, logical_reader.rs and metadata_projection.rs
into standalone diagnostic package (retain license/provenance from
driver). Apply decompressed source patches in native-scid; they omit
unused writer/reachability submodules, adapt only metadata authority,
make unsupported rating kinds explicitly unsupported, and populate
all supported supplemental ratings (C vector entries, D sparse mask).
Use native-scid/probe.rs as src/main.rs. Cargo.toml contains D local
common path; replace with chessdb-owned-rating-facts for C (no compact
feature), then build D with --features compact. Same locked normal
dependency graph, Rust1.97.1, separate targets. Fixture SHA256 verified.
Fixture identity in the diagnostic is a fixed Snapshot, not a production
lineage claim. Native body decoding/normalization remains from the
pinned SCID reader. No production ScidVault changes made.

On official 1339-game fixture: 1315 accepted, identical 24 strict
rejections for undecodable header text. Per-slot borrowed/owned parity
for six text fields, all 14 supported rating facts, unsupported blitz
Elo, game/event date, score, award, ECO, modulo ply count, unsupported
full-move count, and exact provenance bytes/origin/id. Golden digest
13667815112843203245. No silent replacement or omission. The borrowed
metadata sink directly consumes native MetadataView and ProvenanceView
on the same accepted subset, no optional owned payload. Full owned
retrieval calls actual native body decoder and owned reader before
the same metadata sink; these are different work scopes, not a claimed
full conversion speedup. No destination physical write or whole-body
borrowed interchange tested yet. 15 paired C/C2/D blocks per mode,
six timed iterations after warmup. Borrowed zero allocations in
both, paired +1.57% inconclusive. Owned calls 39430->35485 (-3945,
10.0%), requested bytes 37544118->37196958, paired -1.11% interval
[0.9780,1.1776] inconclusive. C includes supported Missing vector
entries for equal facts, unlike original lossy owned adapter.
Strict rejection list in raw pair.json. Cannot qualify native
performance from this small corpus. Need complete native integration,
rich/custom-start and malformed data tests, borrowed-to-borrowed
whole record stream and destination conversion, CBVault/PlyByte
benchmarks, independent physical codec and all prior release gates.
