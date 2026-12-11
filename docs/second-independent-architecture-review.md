# Second independent architecture review — remediation and release hold (2026-12-09)

The full 251-line review was read directly from the owner's Mac.
The reviewed branches are not all the latest performance experiments.
Treat every finding as a tracked verification obligation, not proof that
every suggested replacement is correct or faster. Prior accepted receipts
are historical evidence only for their exact sources and dependency graph.
No package is authorized for publication at this checkpoint.

## Proposed architectural decisions

- Stage GigaChess 0.5.0 rather than conceal breaking soundness changes in
  0.4.2. Preserve 96-byte Board96 v1, 16-bit moves2 and shared type identity.
  Keep explicit cache-skipping replay lanes; validate their boundaries and
  restore caches explicitly before coherent export. Do not add work to
  every decoded ply to implement a cache policy. Keep the wire version in
  its enclosing format, not a gratuitous incompatible reserved-byte change.
  Decide strict/permissive FEN policy with direct Board96 parity fixtures.
- Two waves: first GigaChess 0.5, ChessDB 0.3, CBVault 0.6; later ScidVault
  0.1 and PlyByte 0.3 after their first-public-API/format qualification.
  These are staged choices, not a publication authorization.
- Static shared contracts and driver-native execution remain primary.
  Heterogeneous applications should initially use an app-side enum or
  coarse adapter, not per-record virtual dispatch in ChessDB. Inventory
  actual consumers of each public trait before removing it. The contributor
  event profile already has a real tested consumer (339330f, 9/9);
  therefore the review's zero-consumer conclusion cannot justify deleting
  it. Keep typed extension negotiation and typed error distinctions where
  needed; consolidate only proven duplicate contracts.
- Prefer upstream LMDB/Heed adoption if official qualified 1.0.3 support
  satisfies our durability and portability constraints. Otherwise isolate
  vendored C symbols AND Cargo links identity; renaming links alone is
  insufficient. Require an actual same-process consumer with upstream heed
  and both databases, symbol audit, platform and durability qualification.
  No native vendor publication clearance until this passes.

## Remediation matrix

Status "staged" means implementation committed, not independently accepted.

### GigaChess

- G01 public hash-key indexing, MoveList initialization invariant, ArrayVec
  MoveSink capacity and BMI2 target feature: staged 208ae201.
- G02 logical equality ignores caches and inactive rook coordinates;
  explicit refresh_caches() validates logical state and recomputes caches:
  staged f0f7425f. Audit 17 mutation/undo paths and ensure callers do not
  switch from stale to coherent lanes without restoration. No claim that
  equality is FIDE repetition equivalence or restores skipped clocks.
- G03 externally private Square representation, checked constructors,
  fallible try_new and index access; remove phantom std/simd/bitflags,
  make parallel opt-in: staged 80f97e43. Audit internally generated
  squares and all safe unchecked make/unmake inputs; migrate downstream
  consumers and benchmark against published baseline. Explicit opt-in
  parallel for real parallel consumers.
- G04 debug SAN stack overflow observed on macOS and Linux after initial
  safety changes; isolate baseline vs candidate, fix without increasing
  stack limits as sole solution. Prior CI 48312831178 and 48313581048 failed.
  [Latest CI](https://github.com/itshak/gigachess-rs/actions/runs/48314426167).
- G05 Board96/FEN invariants, safe trusted encode, invalid/kingless board
  boundaries, public error/extensibility policy, public unsafe audit,
  actual MSRV, no-default/parallel/PEXT qualification and fuzzing: open.
- G06 database parser ownership/SAN castling and allocation issues,
  dead A/B branches, module boundaries, docs and tarball footprint:
  open. Do not delete measured paths or historical evidence blindly.

### ChessDB

- C01 explicit annotation inventory authoritative in ReplayPlan:
  a746c1c removes redundant default-inventory refusal and adds positive
  override plus negative cases. Profile 0.3.0 and legal_en_passant direct
  accessor staged in same commit.
  [Archive matrix](https://github.com/forceply/chessdb/actions/runs/48312916881).
  Ordinary CI 48312917541 cannot resolve unpublished GigaChess 0.4.2;
  not a code qualification. Switch final archive/dependency rehearsal
  to selected GigaChess 0.5.0. Recheck profile version against manifest.
- C02 changelog, CDBCUR04 comment and 0.3 migration staged 8b63b9f;
  verify actual published 0.2.0 receipt and all current docs; include only
  consumer-relevant documentation and test fixtures in archives.
- C03 typed native board/start and Move/Square contracts: inventory exact
  wire/borrowed boundaries; remove unnecessary FEN/serialization, not
  deliberate moves2 wire slices. Fixed-size owned Board96 and typed
  accessors where appropriate. Preserve canonical wire identities.
- C04 inventory consumers, remove proven duplicate header/cancel/error
  and unsupported UI fields, define public extension/exec stability
  policy, avoid speculative dyn façade. Review event operation already
  qualified and future contributor requirement. No API freeze yet.
- C05 bounded ranking/cache/cursor resources, terminal demand, test-only
  instrumentation, fuzzing and narrow package contents: open. Require
  query/cursor parity and measured native improvements, not theoretical
  asymptotic claims.

### CBVault

- B01 archive output safety staged bb8f9a6 on cold candidate; bounded
  default decoded member (2 GiB), explicit override via Scratch,
  fallible growth, preserved size-mismatch reporting and append rollback.
  [CI](https://github.com/itshak/cbvault/actions/runs/48313236341).
  Remaining compressed input/table allocation bounds, archive fuzzing,
  budget tests, valid large archive throughput and accurate docs; no
  absolute OOM-proof claim (OS allocation policies still apply).
- B02 existing native matrices remain mandatory. Keyed da3cfc4 original
  13/14, consolidated 16 pass/1 fail/1 incomplete at checkpoint.
  Cold 8774a60 consolidated 17/18, standard/4824 failed; original 10
  success/1 cancelled/3 incomplete. Neither selected. Preserve flags.
- B03 independently qualify the review's older typed CLI metadata
  +12.6%, position +25.0%, combined +29.4% receipts against their exact
  accepted baseline (not just legacy native worker). Evaluate ID-bitset
  pushdown vs current folded name table with missing/undecodable semantics,
  reuse validated plan/per-worker scratch, bound cancellation poll interval,
  remove avoidable board snapshots/variation allocations, borrow modern
  header where lifetime permits. Prove each change with measured ablation
  and no resource regression. Preserve ordered errors and cancellation.
- B04 direct Board96 fields for starts/CTG, borrowed Board start in native
  conversion, bounded StartCache, no FEN round-trip unless text requested.
  Preserve castling-right inference, custom start and Chess960 parity.
- B05 safe read modes/mmap lifetime and concurrent modification contract,
  eliminate CLI process-environment mutation, move write-capable fixture
  helpers out of public packages, inspect mandatory dependencies, hide
  execution implementation types, non-exhaustive options where appropriate,
  fix dotted path and JSON escaping, narrow archive includes and add
  format/annotation robustness tests. No published read-only misclaim.
- B06 final 0.6 manifest and coherent registry dependency graph; integrate
  qualified contributor profile; final independent correctness/resource,
  native and typed performance and exact package acceptance.

### PlyByte

- P01 direct legal EP identity in 40-byte compact key staged e107404;
  [correctness](https://github.com/forceply/plybyte/actions/runs/48314238882)
  and [opening](https://github.com/forceply/plybyte/actions/runs/48314318562).
  Remaining serialized ExactPosition key layout access requires typed
  state accessors or explicitly versioned key conversion.
- P02 native links collision verified. Do not publish until upstream
  solution or independently qualified symbol namespace as above.
- P03 owned versioned little-endian physical schema, no external serde
  layout dependency, explicit provenance namespace/version, Board96
  starts, checked lengths/integrity framing. PBX2 only if intentionally
  supported as explicit transport. Review existing legacy wire adapters
  before replacement; no automatic pre-1.0 compatibility requirement.
- P04 independently reproduce 1M write receipt on exact prior/current
  versions. Fuse replay/validation/summaries/index facts and remove
  redundant PBX2 encode/decode/digests without weakening durable atomicity,
  idempotence or integrity. Qualify throughput/disk/RSS, rollback, read
  performance, cross-format import and 25k/100k/1M workloads.
- P05 4 MiB/game reservation and 64 MiB retention gate confirmed in source.
  Determine accurate admission estimation and actual growth accounting;
  don't simply bypass resource limits. Test concurrent read snapshots
  through 128+ game writes, Windows shared access, map/reader exhaustion
  typed errors, poisoning/drop behavior. No rewrite of LMDB engine.
- P06 native borrowed import/PGN parsing, duplicate legacy core APIs,
  optional exec surface, dead features/research, fuzzing, package
  inventory and final registry identity: open.

### ScidVault

- S01 no public exports/publish=false confirmed intentional development
  hold. Design a minimal real public Database/Session/Driver/limits and
  explicit scoped writer; external consumers must use published API, not
  source path inclusion. No SCID5 claim for 0.1.
- S02 replace serialized pawn-bit offsets with typed ExactPosition accessor
  staged a522a26. [Rust qualification](https://github.com/forceply/scidvault/actions/runs/48313735251),
  [codec runtime](https://github.com/forceply/scidvault/actions/runs/48313741264).
- S03 tag 255 framing present in scanner but owned projection rejects
  unknown compact code; inspect official format oracle and implement
  typed EventDate, canonical PlyCount/EventDate/FEN/SetUp handling,
  conflict policy for flags vs tag start, reencode piece-list initialization.
  Keep historical physical fixtures and original metadata/provenance.
- S04 measure/remove repeated State copies and redundant facts, maintain
  variation semantics, writer allocation and Windows positioned read
  concurrency, atomic publish semantics (do not replace hard_link with
  overwrite-prone rename without safety tests). Bound Names indexing,
  verify attribution/license notices, MSRV, strict includes and exclude
  SCID5 research from initial published surface. Registry dependency
  integration and performance qualification before public API freeze.

## Acceptance

No package publication, new release tag, contributor handoff, or weakening
of gates until applicable findings are independently resolved or explicitly
shown not to be defects with exact evidence. Wave 1 not blocked by Wave 2
product work after its own complete acceptance. All compilation, tests and
benchmarks on GitHub-hosted CI; development branches remain isolated.


## Implementation receipt — subsequent qualification

- GigaChess d7a3fbed completes integration-test Square::new migration,
  uses debug-only non-inlining of the two large replay/movegen bodies,
  leaves release inline attributes unchanged, and adds public checked
  square / move-list reuse regression tests. CI 48316549114 Linux and
  Windows successful, macOS outstanding; prior stack failures retained.
  278887b2 updates six-platform release comparison and exact archive
  reproduction to 0.5.0, including serial default and explicit parallel
  dependency graph. [CI 48317131151](https://github.com/itshak/gigachess-rs/actions/runs/48317131151)
  queued. No conclusion about release performance yet. Ordinary source
  correctness and archive qualification use different exact heads;
  only workflow changes between these heads.
- ChessDB a746c1c staged archive [48312916881](https://github.com/forceply/chessdb/actions/runs/48312916881)
  completed 8/8 SUCCESS against 0.4.2 staged dependency. This is not a
  final graph or publication receipt. Updated docs 8b63b9f and eventual
  0.5 dependency/API migration must be separately qualified.
- CBVault ba00c58 extends bb8f9a6 with explicit packed member budget,
  decoded budget, prefix preservation and scratch reuse tests across
  all four modes; fixes misleading decoder API docs. Default 2 GiB
  limits are a candidate policy, configurable, and must be verified on
  actual large archives. [48316672798](https://github.com/itshak/cbvault/actions/runs/48316672798)
  4/18 passed, incomplete. Predecessor 48313236341 failed one paired
  smoke job; no performance waiver. Remaining direct stream/file
  allocation bounds, fuzzing and all typed query gates remain open.
- ScidVault a522a26 Rust correctness 48313735251 and deterministic
  robustness 48313661500 succeeded. 7890c29 exposes a candidate minimal
  reader facade (Database, Session, Driver, Scratch, Coverage, Limits,
  TextEncoding, ChessDB re-export), bounds-checks decoded name kind,
  migrates independent owned-record/explorer conformance from path
  inclusion to the real public crate. [Rust 48316948992](https://github.com/forceply/scidvault/actions/runs/48316948992)
  and [independent 48316948973](https://github.com/forceply/scidvault/actions/runs/48316948973)
  not complete. Writer, remaining examples, compact tags, public API
  review and final dependency graph still open; publish=false retained.
- PlyByte e107404 correctness 48314238882 9/13 passed at checkpoint,
  paired opening 48314318562 and consolidated 48314312117 outstanding.
  No storage or LMDB changes yet. Do not weaken retention policy simply
  to permit large writes; retain budget accounting and test concurrent
  reads under realistic, separately measured batch growth.
All work on aiserver as debian; tests and benchmarks hosted only.
No releases, no registry mutation, no changes to accepted main branches.


## First successful complete consolidated matrix and 0.5 archive adoption

GigaChess d7a3fbed [48316549114](https://github.com/itshak/gigachess-rs/actions/runs/48316549114)
completed 3/3 SUCCESS; debug SAN stack failures no longer occur in
these suites. Exact 278887b2 [48317131151](https://github.com/itshak/gigachess-rs/actions/runs/48317131151)
6/7 successful, one pending. Package job produced reproducible
gigachess-0.5.0.crate SHA256
9f5a910e45083f51d860bcfac1242afd5bb9f388cd2033ad3c52c79883b35d2c.
Artifact label still says verified-crate-0.4.2; inspected actual archive
filename and .cargo_vcs_info.json, source is 278887b2. Default normal/build
dependency graph only arrayvec; explicit parallel adds Rayon. Fix
artifact label in final workflow without changing historical receipt.
Do not infer complete performance acceptance solely from job count;
inspect paired platform measurements and resolve any adverse ratios.

ChessDB 3601ea42377d8edf1d65cd7e81889083d2e7c19c migrates exact registry
0.5.0 dependencies/lock and pins staged archive to actual hash/source.
All external Square field accesses migrated. ExactPosition typed turn,
variant, legal EP, castling mask/rook accessors added, with independent
104-byte key wire equality tests. [Staged archive 48318707270](https://github.com/forceply/chessdb/actions/runs/48318707270)
7/8 passed, last pending. Ordinary [48318708423](https://github.com/forceply/chessdb/actions/runs/48318708423)
failed all nine jobs: registry 0.5.0 unavailable and obsolete downstream
0.2.1 pins. No claim ordinary registry integration is green. Migrate
downstream manifests/source and use exact staged archive graph until
publication; do not reintroduce release manifest Git patches.

CBVault ba00c58 [48316672798](https://github.com/itshak/cbvault/actions/runs/48316672798)
completed 18/18 SUCCESS. All eight paired gates flags=[] (160 workload
cells). Two inconclusive cells and nine A/A drift cells retained in
receipts. Classic random-moves improves 0.71–4.45% by point estimate,
7/8 intervals below parity; smoke/4824 0.992943 CI [0.982412,1.002030]
inconclusive. Broad/1 improves 11.51–22.72%, /4 4.16–18.38%;
all sixteen broad intervals below parity. Full original-baseline
qualification [48319758039](https://github.com/itshak/cbvault/actions/runs/48319758039)
submitted for exact ba00c58 source. This is the first complete green
consolidated candidate in this remediation chain, not final acceptance.

Independent CBVault direct-start candidate 16476fb4a0ab6ca072431591613ea2870a4499cf
builds from ba00c58. Native setup bitboards and typed GigaChess Board96Fields
replace historical FEN generation; missing castling handling retained,
cache capped at 1024 starts per caller. Test-only historical text
constructor compares all 960 starts, custom start castling/EP/clock,
and cache saturation. Corrected initial implementation's absent EP
sentinel (GigaChess NO_EP=255 vs ChessDB exact key=64). Superseded runs
48318955356, 48318948738, 48319371790 cancelled; no acceptance implied.
[Consolidated 48319580910](https://github.com/itshak/cbvault/actions/runs/48319580910),
[original 48319587705](https://github.com/itshak/cbvault/actions/runs/48319587705).
Further removal of FEN generation when consumers only need binary starts
still open.

Historical review's +12.6/+25/+29.4% are CLI (legacy command paths), not
typed membership benchmark values. Exact original report 47775737900,
baseline e98d8c5. New review-cli-paired workflow reproduces four original
CLI commands on smoke/rich, classic/modern, mapped/positioned, two seeds,
30 randomized blocks, exact ordered IDs, A/A, per-cell median latency
and peak RSS bootstrap intervals. No averaging away adverse cells.
[48319568698](https://github.com/itshak/cbvault/actions/runs/48319568698)
queued. Distinct typed query performance gates also remain mandatory.
Do not infer these historical regressions are solved by legacy native
qualification.

PlyByte e107404 [correctness 48314238882](https://github.com/forceply/plybyte/actions/runs/48314238882)
13/13, [original opening 48314318562](https://github.com/forceply/plybyte/actions/runs/48314318562)
4/4 SUCCESS. ScidVault 7890c29 public API [48316948992](https://github.com/forceply/scidvault/actions/runs/48316948992)
and independent driver conformance [48316948973](https://github.com/forceply/scidvault/actions/runs/48316948973)
SUCCESS, historical SCID3 48316948834 SUCCESS, codec runtime 5/6
passed. Final public writer, compact tags, downstream 0.5 migration,
PlyByte typed key and storage/linking/concurrency work still open.
Windows ownership sidecar is an intentional reliability barrier;
do not remove share_mode(0) without reproducing historical failures and
qualifying a safe replacement.

All changes isolated, pushed. No publication, no release tag, no API
freeze, no relaxation of existing gates. All tests/benchmarks hosted.


## GigaChess-first release preparation

Owner requests GigaChess first, with publication authorized only after
readiness report. Candidate 35aa42701070e6fd1204f4983448d0771aa3e2f0
on experiment/final-release-050 incorporates exact current main history
96444bb23ea0ff69ec385e18b7e85bfcf11c643c and prior safety branch.
[Candidate](https://github.com/itshak/gigachess-rs/commit/35aa42701070e6fd1204f4983448d0771aa3e2f0).

Prior release qualification [48317131151](https://github.com/itshak/gigachess-rs/actions/runs/48317131151)
completed 6 successes, 1 cancelled (macos-15; no completed steps).
Overall failure, not a complete six-platform pass. Artifact analysis:
Linux x64 movegen 1.0733, Linux ARM64 trusted replay 1.0701, Intel Mac
trusted replay 1.0940, Windows x64 ordinary SEE moves 1.2549, plus other
adverse medians. These are point estimates across 2/6 ABBA rounds, not
causal or statistically established regressions. Old workflow checked
signatures but did not gate timings; additionally piped cargo tests
needed pipefail. New workflow fixes both and adds 30 randomized A/A/B
blocks, per-workload 95% bootstrap intervals, raw TSV and JSON receipts,
all six platforms. No confirmed regression may pass; retain
inconclusive cells and A/A drift. Allocation checks remain existing
warmed-core tests. Prior artifact name erroneously said 0.4.2; corrected
to verified-crate-0.5.0. Actual 1.88 consumer check added; MSRV not
claimed until confirmed. Correctness tests explicitly compare caches
after logical Eq change, exercise cache lane restoration and bounded
MoveSink capacity. Documentation accurately distinguishes public perft
checker maintenance from internal slim variants.

[Final correctness 48323368636](https://github.com/itshak/gigachess-rs/actions/runs/48323368636)
and [strict prepublication 48323361536](https://github.com/itshak/gigachess-rs/actions/runs/48323361536)
queued at checkpoint. Superseded 153c3c47 jobs cancelled because
diagnostic comment-line parser and documentation/tests were corrected,
not because of adverse results. No gate waiver. 0.5 archive hash from
278887b2 now historical; ChessDB must consume the final selected archive,
not pin the previous bytes. Requalify downstream.

Candidate README, CHANGELOG, MIGRATION, native geometry, cache contract,
release process and release-0.5.0 documentation updated. Packaged docs
include cache and release contracts. Release workflow is manual,
publish boolean defaults false, verifies six strict gate artifacts,
exact archive/source/hash and actual cargo publish --dry-run, before any
registry authentication; real publication additionally requires main
and matching tag, then protected crates-io-release environment approval.
GitHub environment reviewer itshak verified; only main allowed. No
0.5 tag exists. Existing main's tag-triggered workflow has NOT been
changed; do not tag before promoting the accepted manual-only candidate.
Actual Trusted Publishing token exchange can only be verified during an
authorized publication. No credentials requested or exposed.

Remaining before readiness: complete strict paired results, investigate
confirmed flags, check final MSRV/feature and actual archive receipts,
finish G05/G06 review (public input, cache/undo contract, FEN/Board96
semantic parity, parser ownership, attribution/package scope); document
evidence or defer nonblocking research explicitly. Verify-only release
workflow rehearsal must pass. No claim ready; no release authorization
requested yet. Work exclusively on hosted CI, no server compilation.


## Third independent review: GigaChess integration receipt

Owner authorized incorporating the independent final review, not publication.
Recovered the 18-item findings.json, API inventory, eight OpenSpec proposals
and raw evidence/probes from the reviewer's isolated worktree, without
modifying it. Reviewer branch 70a41111 and unfinished local deliverables
remain independently recoverable.

35aa4270 strict matrix 48323361536 failed: 115 completed timing cells,
40 adverse intervals, Apple Silicon cancelled; Windows checkout and
artifact infrastructure issues are separate from timing flags. Preserve
reviewer's per-cell evidence in reviews/final-independent-050/evidence/current-magic.tsv.
No gate relaxation or regression-free assertion.

91a0607499a1186d131bb6f64b0de050c7375e30 implements GC050-001..007:
- Checked Chess960 castling tests original occupancy, intermediate squares
  with king vacated and rook unmoved, final relocated occupancy separately.
  Both-color witnesses tested across all checked lanes and Shakmaty.
- Plain/relaxed FEN rejects missing/wrong EP victim, occupied target and
  active off-home-rank castling rights; retains valid noncapturable EP.
  Checked diagonal pawn EP branch also verifies victim.
- Borrowed movetext tokenizer respects attached delimiters, numeric move
  number vs zero-castling, braces/semicolon comments, nested variations.
  Unclosed comments/variations and malformed NAGs now fail rather than
  silently truncate. SAN exporter validates first, renders body from
  pre-move state, suffix from post-move state, avoids eager error
  allocation; incomplete final word reports its index after any earlier
  invalid word. Preserve canonical output and null conventions.
- Integrates independent Board96 byte-mutation, checked input and nine
  make/undo lane oracles; exact coherent bytes, cache fields and clocks.
  Further exhaustive Chess960 pair and shared JS parity still required.
- Windows long paths and sparse source checkout adjusted.
[Correctness 48337127547](https://github.com/itshak/gigachess-rs/actions/runs/48337127547)
1/3 successful, Linux passed; [qualification 48337128795](https://github.com/itshak/gigachess-rs/actions/runs/48337128795)
package passed, six platform jobs outstanding.

e9887c26b96fe0db4912a38f20523c8e90e827d0 incorporates GC050-012 common-start
reuse (parse once before either fold, native Board copied per game).
Tests cover partial illegal prefixes, empty games, invalid/empty inputs,
exact counts and minimum witnesses. Reviewer reports approximately 81%
short-game reduction on Linux ARM64. Longer-game study 48330955332 has
11 successful jobs, one macOS serial cancellation. Artifact download
returned HTTP 503 "Egress is over the account limit"; do not claim
cross-platform timing acceptance until receipts recovered.
Same revision addresses GC050-009 and part of GC050-014: exact upstream
UltraChess MIT notice retrieved at ddc2e95cbf9c401ef9e25534b00481a82fda0448,
included in manifest and verified in package; exclude workspace
perft example; rust-version=1.88 (earlier unpacked consumer evidence),
recheck actual new consumer. Preserve exact source provenance distinction.
[Latest correctness 48337498214](https://github.com/itshak/gigachess-rs/actions/runs/48337498214)
pending; [latest qualification 48337499316](https://github.com/itshak/gigachess-rs/actions/runs/48337499316)
package passed, six pending. No local builds.

GC050-013 independent SEE plane projection: inspected actual job logs
48329167198. Four Linux/Windows jobs passed; exact source experiment
relative to 35aa4270. Linux x64 promotion moves ratio 0.935242
CI [0.932249,0.938381], EP moves 0.934168 CI [0.931629,0.937266].
Linux ARM64 promotion square 0.940355 CI [0.936075,0.944694].
Windows x64 promotion moves 0.937680 CI [0.933685,0.943307].
Windows ARM64 threshold replay 0.970083 CI [0.966401,0.972829].
Intel macOS flagged promotion square [1.001759,1.175994] and pin-pairs
[1.029760,1.235744]; macOS26 flagged pin-pairs [1.012465,1.109749].
Retain reviewer patch and exact logs as evidence; do not merge before
full attribution, despite clear gains elsewhere.

GC050-008 performance remains blocking. GC050-010/011/014/015/016/017/018
remaining API width, tables, documentation/provenance, dormant paths,
stronger benchmark witness and native typed-start/stream work tracked
in imported findings and proposals. Do not infer every item resolved.
Explicit PEXT paired gate and full JS shared vectors still outstanding.
ChessDB final archive hash changes again; defer publication pins until
GigaChess exact qualified archive. No package or tag published.


## Native index review and focused performance attribution

e9887c26 correctness 48337498214 completed 3/3 SUCCESS; exact package
job in 48337499316 succeeded. Four platform timing failures observed:
Linux x64 render-FEN CI [1.017275,1.022384]; Linux ARM64 trusted
replay [1.031382,1.032663], checked replay [1.012702,1.017999],
validated captures [1.088305,1.111324]; Windows ARM64 movegen
[1.027823,1.035718], trusted replay [1.027874,1.032099] and multiple
geometry cells; Windows x64 multiple SEE cells (EP moves
[1.039511,1.043348]). Retain all flags in original CI logs.
macOS jobs outstanding. No causality assigned, no gate waiver.

GC050-010 staged in d0ac150d, corrected test reference cast in
c27136871c9e1d681fe08a566675fd5b2a70d96c. Native ReplayOutcome,
hash-stream ply indices and MoveStats witness indices use usize;
no silent u32 narrowing. Add typed native start entry points
replay_moves2_stream_from and position_stats_from; exact count and
variant parity tests plus synthetic witness >u32::MAX on 64-bit.
Migrate historical corpus undo/illegal rejection assertions to exact
Board96 equality (GC050-018). Existing CBVault consumers of
replay_moves2_hashes extract only hash; final downstream integration
still required. Native witness representation may enlarge MoveStats
on 64-bit; must measure real-batch memory and throughput separately
before accepting this API/representation. No claim this is a speedup.
First d0ac CI 48339755777 / 48339757701 failed due remaining test
reference cast; fixed and superseded jobs cancelled. Corrected
candidate qualification 48340223677 submitted; exact source
correctness also dispatched. See final-release-050 branch.

Independent performance branch experiment/050-perf-attribution
4474ca325c14a899cd82c23b8c26c9ded7e35167 pins corrected c271 source.
Four isolated source changes in disposable hosted trees, not merged:
  planes: reviewer's direct native role/occupancy projection for SEE;
  events: reuse already resolved destination piece, side-specific
          source lookup and fixed castling geometry;
  list: safe capacity-checked slice writes, publish initialized length
        after each complete batch, test native MoveList materialization
        in legal_moves instead of direct ArrayVec sink;
  hash: safe Polyglot row/square indexing, no newly unchecked access.
Each of six platforms (including macos-26 for Apple Silicon study)
runs 30 randomized A/A/B blocks, exact existing signatures, raw
receipts, native geometry, cache, allocation and real-game oracles.
Each arm compared independently against corrected source, not against
another optimization. This is attribution only; selected changes
must also pass published 0.4.1 strict release matrix and PEXT gates.
Superseded attribution 48339963807 cancelled due corrected reference
test; new exact branch run submitted. No optimization accepted merely
from structural reasoning. Retain full historical evidence; no
publication authorization requested.


## Attack-table contract, dual-backend gate and FEN attribution

c2713687 corrected native index API [48340237336](https://github.com/itshak/gigachess-rs/actions/runs/48340237336)
3/3 SUCCESS. Previous e9887c26 full 48337499316 completed package
success and six timing failures. c271 exact default gate 48340223677
package passed, five timing failures and one outstanding. Linux x64
parse-FEN [1.026291,1.061159], render-FEN [1.030165,1.095056],
EP SEE squares [1.013050,1.029955], EP SEE moves [1.012374,1.029381].
Do not infer regression closure.

Attribution [48340255343](https://github.com/itshak/gigachess-rs/actions/runs/48340255343)
12 failed, 12 incomplete at checkpoint. Existing tested arms:
- MoveList materialization rejected as universal path: Linux x64
  movegen [1.238044,1.241929], make-undo [1.318206,1.323991];
  Windows ARM64 movegen [1.162748,1.170814]. Keep direct ArrayVec sink.
- Safe hash row indexing rejected in present form: Windows x64
  trusted replay [1.004429,1.011942], ARM Linux
  [1.011263,1.020382]. Keep checked public hash access.
- Event reuse on Linux x64 validated capture events 0.970932
  CI [0.969336,0.973625], but EP SEE moves [1.009307,1.020948],
  and other platform failures. No merge.
- Direct SEE planes Linux x64 promotion moves 0.937291
  CI [0.930526,0.941667], EP moves 0.942145
  CI [0.938208,0.949089], sampled replay [1.009207,1.020670].
  Real measured special-case gains but overall gate fails.
  Keep independent experiments and collect remaining cross-platform
  evidence; no architecture-specific dispatch without its own proof.

GC050-011 staged 5c9fe772d302c9ec666a0026697fa1e7aeb0119c:
remove disconnected public runtime tables()/Tables/SliderTable
and unreachable legacy fallback/magic builder (218 deleted lines).
Production slider kernels still use existing generated descriptors;
no algorithmic change. New allocation-free typed blocker masks
and active-backend inspection; retain independent slow-ray oracle and
exhaustive blocker subsets. Migration guide/changelog updated. Actual
consumer compatibility must be reviewed; no backwards shim required
for pre-1.0. Correctness 48342010801 queued, package in original
48342011872 passed; supersede its remaining single-backend jobs
with dual-backend qualification.

d30487bed7d8b0ba8bfb2f5ee6b350b540bb4607 enforces both magic and
PEXT feature comparisons on six platforms, including ARM fallback
and macos-26 Apple Silicon runner. Exact package + twelve 30-block
performance receipts, all 23 cells per receipt, matching source and
backend required by manual release verifier. No threshold changes.
[Dual-backend matrix 48342343482](https://github.com/itshak/gigachess-rs/actions/runs/48342343482)
13 jobs queued. Verify actual workflow/source qualification and
artifact retrieval before publication. Publication still owner-gated.

c0b10374c8ca1b1c0126368880b66629ec9624b4 branch
experiment/050-fen-attribution adds two isolated diagnostic arms:
six role-plane rendering with ASCII mailbox and shared occupancy;
skip redundant castling admission work for no rights and already
validated orthodox fast path. Stricter EP/castling validation remains
unchanged. Same-source core paired A/A/B study, three affected
platforms, two arms. Exact untimed witness: FEN bytes, complete
ordered moves, keys and Board96 for historical deterministic games
and special starts; existing chess960, Board96, input and regression
tests. No production runtime change, no replacement of complete
release gate. [48342708236](https://github.com/itshak/gigachess-rs/actions/runs/48342708236)
six jobs queued. Stronger witness may be incorporated in release
workflow after validation (GC050-016).
All compilation, tests and benchmark jobs hosted. No publication.


## Dual-backend failures investigated and corrected portable CI

5c9fe772 attack-table cleanup correctness [48342010801](https://github.com/itshak/gigachess-rs/actions/runs/48342010801)
completed 3/3 SUCCESS. d30487be dual-backend
[48342343482](https://github.com/itshak/gigachess-rs/actions/runs/48342343482)
package succeeded; twelve platform jobs failed. Ten measured timing
flags, two CI script failures: macos-15-intel/magic (148439963751) and
macos-26/magic (148439963806) stopped before timing with Bash 3.2
features[@]: unbound variable. Both passed earlier regression suites.
Do not conflate infrastructure failures with regressions or treat them
as accepted. Example actual adverse CIs:
- Linux x64 magic render FEN [1.016186,1.021598], sampled SEE replay
  [1.010080,1.019544].
- Linux ARM64 magic trusted replay [1.009782,1.014752], EP SEE moves
  [1.005413,1.012164]; Linux x64 PEXT trusted replay
  [1.104892,1.126928].
- Windows x64 magic EP SEE moves [1.033543,1.044337].
- Intel macOS PEXT trusted replay [1.057404,1.069077].
No gate relaxation; actual logs retained. Previous c2713687 default
48340223677 finished package success and six failed platform jobs.

7fd3fdc50b6efbe694a3715b50a0bd905536a750 fixes portable shell argument
handling: initialize Cargo args with --locked, append optional PEXT
feature, eliminate duplicate --locked. Same feature graph, no changed
timing thresholds. [Correctness 48353331333](https://github.com/itshak/gigachess-rs/actions/runs/48353331333)
and [dual backend 48353245334](https://github.com/itshak/gigachess-rs/actions/runs/48353245334)
submitted, queued. Current release preparation branch remains isolated.

Completed diagnostic 48340255343: 3 success, 18 failed, 3 cancelled.
Direct SEE native planes passed Intel macOS, Windows ARM64 and x64;
Linux x64 sampled SEE flagged, ARM64 Linux pin and x-ray tiny adverse
intervals, Apple Silicon cancelled. Windows x64 promotion moves
0.946669 CI [0.938637,0.951211], EP moves 0.937289
CI [0.931534,0.949830]; Windows ARM64 sampled replay 0.981954
CI [0.978005,0.986411]. Intel Mac promotion moves 0.947652
CI [0.916013,0.964945]. Retain all other adverse cells, no merge.
Six-plane FEN attribution 48342708236: 2 success, 4 failed. Render
rejected, Linux x64 [1.129925,1.140478], ARM64 [1.431503,1.442328].
Parse shortcut ARM64 Linux 0.987130 and Windows ARM64 0.986418 with
CIs below parity; Linux x64 parse [1.057966,1.063207]. Reject universal
adoption. Full exact witness checks passed in completed timing jobs.

New isolated source candidates (not merged):
- e818e32c39171689195d89c6bd0e5986b3c866e4
  experiment/050-see-reuse builds direct native planes and reuses one
  projection across candidate captures for square exact/threshold SEE.
  Keep pseudo-legal validation, capture identity and post-capture
  safety. Test every target, every source/promotion combination,
  both exchange modes and multiple thresholds against individual
  move evaluation, across deterministic legal games and special
  starts. No claimed gain yet.
  [48353257241](https://github.com/itshak/gigachess-rs/actions/runs/48353257241).
- d1dd2b589ee0dec60015c4e2b38cdc346bee6a46
  experiment/050-orthodox-fen specializes orthodox castling field
  emission using active rights. Chess960 unchanged. Differential
  tests all 16 masks, both colors, ordinary and extra rooks, maximum
  clocks, explicit Chess960 and checked Board96 roundtrip.
  [48353266675](https://github.com/itshak/gigachess-rs/actions/runs/48353266675).
  Both exact-source full dual-backend runs queued; previous runs
  48352842082 and 48353012950 cancellation requested because same
  Bash 3.2 workflow defect corrected before selecting evidence.
- 253261d585042091b7fbd76f12757e7dcb717b97
  experiment/050-rights-fast-path changes only the ordinary move
  castling-rights relevance guards. For orthodox non-king moves,
  endpoints away from both home ranks cannot change rights under
  existing table semantics. Chess960 and king/home-rank moves retain
  existing calculation. Compare against exact corrected 7fd3fdc5
  source on Linux x64/ARM64 and Windows ARM64, full ordered
  moves/FEN/Board96/key witness plus existing independent and
  allocation tests, 30-block A/A/B core and geometry receipts.
  [48353560804](https://github.com/itshak/gigachess-rs/actions/runs/48353560804)
  queued. No acceptance by reasoning; only measured gains can
  justify final integration.

All new worktrees clean, no local build/test/benchmark execution.
GigaChess 0.5.0 remains blocked. No registry publication, release tag
or weakening of performance gate. Exact final package and downstream
qualification must follow accepted source.


## Matched regression attribution and runtime BMI2 research

At checkpoint, 7fd3fdc5 correctness 48353331333 2/3 passed, one
outstanding. Exact dual-backend 48353245334 package passed, seven
timing failures, five incomplete. Linux x64 PEXT trusted replay
again adverse [1.103226,1.127320] (previous [1.104892,1.126928]);
Linux x64 magic render-FEN [1.015431,1.021161]; ARM64 Linux magic
trusted replay [1.006861,1.016987]. These reproducible flags require
root-cause work, not blind retry.

Reject current SEE-reuse and orthodox-FEN revisions for integration:
e818e32c 48353257241 package passed, four timing failures, eight
incomplete; ARM64 Linux magic sampled SEE [1.057088,1.061150],
threshold SEE [1.071569,1.076275]; x64 Linux magic sampled SEE
[1.048312,1.053267]. Native planes alone had gains in prior experiment,
but square-level projection reuse is not acceptable in this form.
d1dd2b58 48353266675 package passed, six timing failures, six
incomplete; Linux x64 magic trusted replay [1.022731,1.028422],
PEXT trusted replay [1.232368,1.246327], ARM64 magic validated
capture events [1.101635,1.109369]. Do not assert causal connection
from unmatched full baseline comparisons. Orthodox FEN field
specialization has no production acceptance. 253261d5 rights study
48353560804 ARM64 Linux failed matched same-source comparison:
trusted replay [1.118271,1.127959], checked [1.062509,1.064729].
Other two jobs outstanding. Reject as universal optimization.

New isolated runtime BMI2 attribution b42df0dfea9cdc6a113fcc514f7eca332ea40e60
experiment/050-pext-attribution, [48355653897](https://github.com/itshak/gigachess-rs/actions/runs/48355653897).
Two independent disposable-tree arms versus corrected 7fd3fdc5
on Linux/Windows/Intel macOS x64: (1) entire table lookup in
BMI2-annotated function (checked index retained), (2) register-only
PEXT instruction with explicit runtime BMI2 guard, no memory,
stack or flags effects, and compile-time intrinsic retained for
BMI2 target builds. Both are experimental; require safety review
before selection, no unsafe unguarded intrinsic or memory access.
Actual active hardware backend reported and required for hardware
timing attribution, exhaustive slider and independent position oracles,
full 23-cell paired timing. Corrected generated witness newline;
superseded 48355494420 cancelled. No claim the target-feature boundary
is the actual cause yet; trusted replay primarily uses HQ checkers,
so indirect instruction-layout effects are plausible too.

New matched historical stage research 70a59bfad779ae240b93bce6314f33ac6238661d
experiment/050-stage-attribution [48355983397](https://github.com/itshak/gigachess-rs/actions/runs/48355983397).
Identical current benchmark source, 30 randomized paired blocks,
A/A and adjacent stage comparisons, exact signatures, binary hashes
and sizes, compiler/CPU evidence. Stages A published d7aa838,
D optional-parallel da6d5cb, S safe-API 208ae201, E logical Eq f0f7425,
Q Square/feature 80f97e43, I input fixes 91a06074, B 7fd3fdc5.
Linux x64 magic/PEXT and Linux ARM64 magic. Historic sources used
only as controlled benchmark comparisons on existing valid inputs;
no unsafe historical change reintroduced to release source.
Stage comparisons are attribution, not replacement release gates.
All new jobs hosted, no local compile/tests. Current release candidate
unchanged, no publication or tag. Wait for matched evidence before
further speculative micro-optimization combinations.


## Runtime BMI2 attribution results and stronger untimed witnesses

7fd3fdc5 correctness 48353331333 completed Linux and Windows,
macOS cancelled; rerun requested for cancelled job, not accepted as
green. Dual-backend 48353245334 package success, nine platform flags,
three incomplete. Intel macOS magic now executes after Bash fix and
flags trusted replay [1.054535,1.104841] and EP SEE moves
[1.072201,1.098196]. No infrastructure waiver.

Matched rights shortcut 48353560804 completed 0/3 successful.
Linux x64 trusted replay 0.986479 CI [0.984117,0.987438], but
checked replay [1.012806,1.015189] and ordinary SEE adverse;
Windows ARM64 trusted replay [1.040176,1.043030]. ARM64 Linux
trusted replay [1.118271,1.127959]. Reject universal adoption.

Runtime BMI2 48355653897 four completed cells:
- guarded-instruction Windows x64 complete 23-cell gate passed;
  EP SEE moves 0.905739 CI [0.900277,0.921357]; trusted replay
  1.003500 CI [0.996664,1.008069] inconclusive.
- guarded-instruction Linux x64 EP SEE moves 0.876580
  CI [0.874788,0.878756], trusted replay 0.999222
  CI [0.998095,1.000565] inconclusive; perft regression
  [1.031120,1.037109]. Not accepted.
- lookup Linux x64 trusted replay inconclusive; xray [1.044374,1.047338],
  checked replay [1.005835,1.035000]. Windows x64 lookup trusted
  replay [1.010089,1.044107]. Not accepted.
- Intel macOS arms queued. Runtime BMI2 detection true for all four
  measured jobs. Retain exact experiments. No evidence either
  solves the original trusted-replay regression. Guarded instruction
  remains experimental, not a release safety recommendation.

New b3bf497c20db69669cf24553dad8e501680dfc45
experiment/050-full-witness [48358147080](https://github.com/itshak/gigachess-rs/actions/runs/48358147080).
Two hosted Linux jobs, magic and PEXT. Common source on current
candidate and published historical source. Full untimed FEN,
Board96, hash, both-color attacker masks/counts, pins/xray relations,
all-square exact and threshold SEE in both modes, ordered legal moves,
move-event facts, checked/trusted transitions and exact cached-state
undo bytes for deterministic sampled games and special positions.
Explicit FEN variant retained. Existing dedicated defect oracles
remain authoritative where intentional behavior changes, not forced
parity with known-invalid historical input. Qualification pending.
Independent branch only; no effect on production timed harness.
If successful, integrate witness into final release gate (GC050-016).

Historical-stage attribution 48355983397 all three jobs in progress.
No additional speculative production optimization selected in
absence of matched stage results. Remaining jobs for already-rejected
SEE reuse 48353257241 (8 timing failures, package passed) and orthodox
FEN 48353266675 (7 failures, package passed) cancellation requested
to prioritize attribution. Completed failures remain evidence.
Current production preparation branch unchanged at 7fd3fdc5.
All builds/tests/benchmarks hosted; no publication or gate waiver.


### First matched historical result and exact witness receipt

48355983397 Linux x64 magic job 148489221280 SUCCESS
(attribution completion, not release acceptance).
All 23 workload signatures match across seven exact historical stages.
Trusted replay B/A 0.841765 CI [0.836592,0.850714] on this runner,
with S/D 0.839601 [0.834570,0.847956], Q/E 1.131303
[1.121104,1.139005], I/Q 0.867951 [0.858336,0.872087].
Do not extrapolate to other runners/backend. Checked replay B/A
1.000748 [0.993926,1.004821] inconclusive. Parse-FEN B/A
0.963328 [0.962543,0.963916]. Render-FEN B/A 1.019664
[1.015449,1.021301], Q/E 1.020141 [1.017067,1.022178],
I/Q 1.011046 [1.007030,1.012736]; source renderer unchanged across
these stages. Code generation/layout plausible but not proven.
Sampled SEE I/Q 1.026969 [1.024022,1.037214], B/A 1.010374
[1.008561,1.016115]. EP SEE moves B/A 0.993935
[0.984404,0.999244]. PEXT and ARM64 stage jobs incomplete.
No previous flags waived.

Full witness 48358147080 2/2 SUCCESS. Both magic and PEXT produce
35,445 identical lines on historical/current builds; all four files
SHA256 6b8ae62bf4cc94d53e3bea7d1d0e667546fac8109a1a1793983fb5554057957d.
Independent full output witness ready for final gate integration.
This does not test every possible position or establish performance.

New isolated FEN ASCII candidate 5ec9ea362b282950aef8f9d8dd627846e327f65d
experiment/050-fen-ascii [48358677683](https://github.com/itshak/gigachess-rs/actions/runs/48358677683).
Keep original twelve bitboard traversal order; store final ASCII
piece byte rather than mailbox role code and later table lookup.
Do not change castling/EP/clock formatting. Coherent board invariant
required; debug assertion on zero occupied mailbox entry. Must review
malformed editor-board behavior before acceptance (old path panicked,
new release path can emit NUL on inconsistent role/occupancy).
Four same-source jobs Linux x64/ARM64 magic/PEXT, exact full witness,
existing correctness/allocation tests and strict 23-cell timing.
No measured speedup claimed. Current preparation unchanged.
Correctness macOS retry successfully requested with gh run rerun
--job 148479616360; run 48353331333 queued.


### Completed matched stages and strengthened release gate

48355983397 historical attribution completed 3/3 SUCCESS (all
measurements/signatures collected, not performance acceptance).
Linux x64 PEXT trusted replay B/A 1.193441 CI [1.182207,1.207521],
Q/E 1.024109 [1.010712,1.034256], I/Q 1.148293
[1.131978,1.168260]. Initial safety S/D inconclusive
[0.994748,1.009717]; A/A drift [1.002023,1.018669] too small
to account for full adverse ratio. Checked replay B/A 0.995435
[0.991850,0.999294]; make-undo 0.939489 [0.936576,0.944670].
Trusted transition body itself unchanged in I/Q release semantics;
cannot attribute 14.8% to additional actual checked work on trusted
path. Investigate compiler/layout, not remove correctness.
Linux ARM64 magic trusted B/A 1.012892 [1.008718,1.016276],
Q/E 1.036071 [1.031775,1.042299], I/Q 0.964264
[0.958820,0.968731]; movegen 1.008518 [1.005492,1.010431],
render-FEN 0.967767 [0.966153,0.969031]. Different effects across
architectures/backends. All previous failed timing receipts retained.

Direct ASCII FEN 48358677683 0/4 passed complete paired gate.
Render latency ratios x64 magic 0.885873 [0.876585,0.901820],
x64 PEXT 0.979238 [0.976750,0.981228], ARM64 PEXT
0.978371 [0.975503,0.979311], ARM64 magic 1.209106
[1.204308,1.211008]. Other adverse workload intervals also
present. Reject universal adoption; retain gains as research, not
merge the experimental malformed-board behavior change.

7fd3fdc5 correctness 48353331333 now 3/3 SUCCESS after cancelled
macOS retry. a4e5b5e7e33a4f63ed13910e25bde5fdeb7592b8 integrates
qualified full-output witness into candidate source package and
all twelve platform/backend release jobs. Require byte equality,
35,445 lines, SHA256 receipt, verify actual output files again in
manual publication verifier. Timed gates unchanged. Historical valid
inputs only; independent defect tests cover intentional semantic
corrections separately. [48360161601](https://github.com/itshak/gigachess-rs/actions/runs/48360161601)
13 jobs queued; no production runtime changes in this commit.

55fb3ed3d74a55d27a46b97864996b6f445e05fd branch
experiment/050-input-layout [48360274384](https://github.com/itshak/gigachess-rs/actions/runs/48360274384)
eight diagnostic jobs Linux x64/ARM64 magic/PEXT, two isolated
arms: rare checked EP victim validation and castling admission
outlined, retaining all conditions; separately outline trusted
make_move_unchecked to test instruction footprint rather than
changing transition semantics. Exact same-source full-output parity,
independent input/castling/cache/allocation/geometry tests, 30-block
23-cell paired comparisons, size/disassembly of actual timed binaries.
No candidate selected yet. No further historical safety rollback.
All tests and builds hosted. No publication or threshold changes.


### Full-witness release matrix, outlining rejection, and SEE work reduction

a4e5b5e7 [48360161601](https://github.com/itshak/gigachess-rs/actions/runs/48360161601)
completed 2 successes (package and macos-26 PEXT-enabled fallback),
10 platform timing failures and one cancelled (macos-26 magic).
The full native output witnesses precede timing; the measured failures
are performance flags, not evidence of mismatching chess results.
Linux x64 Magic trusted replay 0.998636 [0.997697,0.999352],
PEXT trusted replay 1.005536 [0.990413,1.010688] inconclusive,
in contrast to previous >10% adverse intervals. Do not declare
regression resolved: source runtime unchanged from 7fd3fdc5,
runner/codegen variability still requires attribution. PEXT Linux
x64 promotion SEE moves [1.052838,1.062391], FEN parse
[1.018348,1.041392]; Windows x64 Magic EP SEE moves
[1.036178,1.042398], ARM64 Linux trusted replay
[1.009454,1.017501], Intel macOS Magic trusted replay
[1.058586,1.103860]. No timing waiver. Previous 48353245334
finished package success, ten timing failures and two cancellations.

55fb3ed3 [48360274384](https://github.com/itshak/gigachess-rs/actions/runs/48360274384)
all eight layout experiments failed strict paired timing. Reject
both universal outlining alternatives. Linux x64 PEXT admission
trusted replay [1.032130,1.050793], checked [1.018913,1.026727].
Trusted transition outline Linux x64 Magic [1.216389,1.227515],
PEXT [1.174900,1.179885], ARM64 Magic [1.062305,1.067596].
Retain source and assembly artifacts; no release merge.

BMI2 48355653897 completed two successes, four failures. Intel
macOS entire lookup passed all 23 cells, trusted replay 0.933576
[0.905709,0.954034], EP SEE moves 0.937516
[0.890132,0.958222]. Guarded instruction Intel Mac trusted replay
0.957188 [0.923584,0.992156], EP SEE 0.891140
[0.788238,0.918394], but perft [1.002753,1.069772].
Windows x64 guarded instruction success as recorded previously.
No cross-platform acceptance; do not merge new asm solely for gains.

0597cc8c037287f25ba24ad036fc52685157266c branch
experiment/050-see-bounds [48377489183](https://github.com/itshak/gigachess-rs/actions/runs/48377489183)
six same-source diagnostic jobs, two independent work-reduction arms
on x64 Magic/PEXT and ARM64 Magic:
- non-promotion target rank exchange gain ceiling: every initial
  recapture earns at most victim material value and optional replies
  cannot reduce the opponent's score below zero. Skip enumeration
  if existing alpha already reaches that ceiling; stop once bound
  reached. Edge ranks retain all promotion branching. No heuristic
  LVA-only pruning, no public behavior change intended.
- resolve known-side source piece code once and reuse existing
  pseudo-legal validator with that code; no removal of move
  admission, victim identity or legal king-safety checks.
Require exact established full witness plus independent extra
custom-material output comparisons, threshold/exact parity for
zero/nonmonotonic/extreme u16 values, i32 thresholds, ordinary
and special starts, existing independent correctness/allocation
tests. 30 randomized A/A/B blocks and assembly/size evidence.
No speedup claimed until results. Production candidate remains
a4e5b5e7. All builds/tests/benchmarks hosted. No registry publication.


## Original reviewer recovery and production integration

Owner authorized the original reviewer to develop/profile/test locally on
the Mac and aiserver through SSH, retaining hosted cross-platform final
acceptance. Reviewer exhausted his session limit, leaving substantial
uncommitted source in
/home/debian/worktrees/gigachess-final-production-remediation-050.
Recovered exact source and research files, preserved as
[f1f53550291d2922334f234d7691eadc5da6b4f8](https://github.com/itshak/gigachess-rs/commit/f1f53550291d2922334f234d7691eadc5da6b4f8)
on experiment/final-production-remediation-050. Original worktree now
clean; subsequent implementation isolated in
/home/debian/worktrees/gigachess-050-remediation-integration.

Recovered changes: compact Option<NonZeroUsize> one-based optional
game witness with sample_game() accessor; direct one-pass SAN hash
replay through shared visitor; reject stray closing braces/malformed
NAGs inside ignored variations; single aligned slider attack shortcut;
SEE irrelevant-slider and impossible-square-candidate pruning;
pins reuse native color occupancy; xray line candidates use empty
rays and exact between occupancy; checked legality reuses source
piece code and fast disposable board fallback; remove unreachable
alternative movegen/board/display branches; build.rs static BMI2
table/index consistency assert; crate doctest and links; extreme
custom-material SEE tests. No performance acceptance by inspection.

First local exact f1f53550 targeted test set passed 103 tests.
[7bc0949822d3726e234fad9ef0b421fd8237826b](https://github.com/itshak/gigachess-rs/commit/7bc0949822d3726e234fad9ef0b421fd8237826b)
adds independent coordinate oracle for arbitrary hypothetical
occupancies (including identity/occupancy distinction), largest
representable native slice-index witness, one-pass codec error and
output parity, current corpus accessor, migration/changelog, hosted
matrix branch trigger. Local follow-up passed 64 library, 9 input,
10 geometry, 1 custom-material SEE, 1 doctest, 11 parallel database
tests. Existing selected downstream worktrees had no sample_game
field consumers; historical review probes intentionally retain
their original source API and new corpus_current.rs uses accessor.

Memory independently measured from actual crates with separate
Cargo target directories, Rust 1.97.1 x86_64 Linux:
- a4e5b5e7: size32, map capacity 28672 for 17728 entries,
  live bytes 1343504; capacity 1835008 for 1000000 entries,
  live bytes 85983248.
- 7bc09498: size24, identical capacities; live bytes 1081360
  and 69206032 respectively. Exactly 16 MiB saved at million
  distinct positions, 19.51% lower map allocation; not whole
  application RSS or throughput measurement.
Important local experiment defect: shared Cargo target directory
across same-version path crates reused stale artifacts. First
memory probe and initial full comparison are invalid and discarded
(initial comparison hit missing sample_game() because stale control
library selected). Corrected independent output roots per arm.
[1ce13df8a9e95d0d0ea8dc19e18b25bcef587743](https://github.com/itshak/gigachess-rs/commit/1ce13df8a9e95d0d0ea8dc19e18b25bcef587743)
records raw isolated memory receipts and reproducible local study
script, research-only [skip ci] commit. Runtime qualification source
remains 7bc09498.

[Correctness 48398658538](https://github.com/itshak/gigachess-rs/actions/runs/48398658538)
Linux and Windows passed, macOS queued at checkpoint.
[Release matrix 48398661430](https://github.com/itshak/gigachess-rs/actions/runs/48398661430)
package passed, twelve platform/backend jobs outstanding.
Local study exact published d7aa838, prior a4e5b5e7, candidate
7bc09498 separate source/target directories and actual common
benchmark source, 300-game corpus repeated to 3000 games,
full native and custom-material witnesses, allocator measurements,
8-block A/A pilot pinned CPU4. Aiserver Intel Xeon E5-1620 v2
(no hardware BMI2); local pilot does not replace hosted qualification.
Evidence path /home/debian/worktrees/gigachess-050-remediation-isolated-evidence.
Reviewer reported 11/12 longer-game study jobs with 17728 matching
position records, serial gains 6–16%; confirmed hosted job counts,
independent local exact comparison in progress. Do not claim final
speedups until actual local/hosted evidence. Publication hold remains.


### Recovered implementation: exact local parity, database throughput and perft attribution

7bc09498 isolated three-version local comparison completed; independent
target directories and exact source archives for published d7aa838,
control a4e5b5e7 and recovered implementation. All three produced
17728 identical sorted corpus statistics rows SHA256
0fa17521b7c25be3517e6921ae56a7d261da5206f3b7c2d930ef6ccc99a586b0,
180608 identical custom-material SEE lines SHA256
484846776525c653eb8690aa43c798a852015a9112782aeaae48a8e8eb4f8cd9,
and established full native witness. Eight-block local A/A pilot,
CPU4, Ivy Bridge x86_64, not final hosted acceptance. Candidate/published:
trusted replay 0.932311 [0.929550,0.937039], checked 0.971591
[0.967760,0.979412], parse 0.969362 [0.956637,0.973282],
perft 1.062324 [1.028813,1.073055], render inconclusive.
Sampled SEE 0.522600 [0.515751,0.526003], xray lines 0.250537
[0.248942,0.251640], complex move SEE 0.846329
[0.835190,0.873275], EP moves 0.916854 [0.904748,0.922490].
Raw pilot receipts committed in 956a5ab4ac197db3ac13148d9d0885e8b05b27df.
Do not claim all performance regressions resolved.

48398661430 Linux x64 Magic: five adverse cells, chiefly perft
[1.033638,1.035656], checked replay [1.010083,1.014282].
Substantial gains against published: ordinary square SEE 0.880125,
complex move SEE 0.882605, xray lines 0.241358, sampled SEE
0.539997, pin-pairs 0.937513. Linux x64 hardware PEXT trusted
replay [1.104149,1.134963], perft [1.120582,1.123737],
parse [1.066342,1.068622], yet xray 0.234754 and sampled
SEE 0.521947. Both ARM64 Linux configurations flag perft about
12.9%, plus marginal movegen and make/undo; no geometry flags.
ARM64 xray ratios about 0.2077/0.2079 and sampled SEE about
0.4985/0.4968. Preserve geometry and SEE gains while isolating
board regression. No waiver for adverse cells.

New database pilot: 16 randomized blocks, A/A, exact common corpus,
300 games repeated ten times, 17728 distinct positions, 192540 visits.
Control a4e5b5e7 vs candidate 7bc09498. Exact SAN/moves2/per-ply
hash output matches across 19854 lines SHA256
d0d1640d8d495c0c97b890bff1b573575919ba670c3f8095421066b96de05dcc.
Hash-movetext ratio 0.716282 [0.702572,0.723350], parse-movetext
0.989979 [0.974083,0.999082], position-stats 0.981015
[0.977316,0.985899]. A/A intervals all cross parity.
This is a local integrated comparison, not isolated attribution to
one change. Reproducible database_workload.rs and database_pairs.py
retained. Compact statistics saves 16 MiB at million distinct positions
as independently measured above.

New two-arm local board study in disposable archived source trees
pinned 7bc09498: remove singleton slider branch while keeping
reviewer cleanup (hq), or restore original move-generation dispatch
alone (dispatch). All database, geometry, SEE and input repairs
unchanged. Compare against exact recovered candidate using isolated
target directories, native geometry/cache/castling/contract tests,
full witness, 8-block matched core/geometry pilot. Scripts committed
956a5ab4. Evidence path
/home/debian/worktrees/gigachess-050-remediation-board-isolation.
Study started after database pilot, no overlapping local timing
experiments. No production code changes in this turn. Final source
remains 7bc09498, research-only commits not substitute for new final
qualification. Hosted matrix remains active, publication blocked.


### Recovered perft regression attribution and release documentation closure

48398658538 exact 7bc09498 hosted correctness completed 3/3 SUCCESS.
48398661430 package passed, ten platform/backend timing failures,
one cancelled (macos-26 Magic), Intel macOS Magic still incomplete
at this checkpoint. Windows ARM64 perft intervals [1.120781,1.122037]
Magic and [1.120570,1.121705] PEXT fallback; Windows x64 hardware
PEXT perft [1.091089,1.096643]; Apple Silicon PEXT fallback perft
[1.037901,1.076142]. Geometry gains reproduce broadly:
Windows ARM64 Magic xray 0.209227, sampled SEE 0.514532;
Windows x64 PEXT xray 0.212065, sampled SEE 0.540583;
Apple Silicon PEXT fallback xray 0.233043, sampled SEE 0.503754.
Full output witnesses and correctness checks precede the timing
failures; no publication acceptance.

Local 8-block matched board-kernel isolation against exact recovered
7bc09498, pinned CPU4, separate source/target directories. Initial
dispatch arm extraction duplicated generate_visitor/count_legal_moves
and failed compilation; fixed extraction anchor at MoveSink comment
76378c91; no invalid timing used. Both corrected arms passed targeted
tests and 35445-line exact witness. A/A board and geometry intervals
cross parity. Removing singleton-slider shortcut (hq) worsened trusted
replay 1.130482 [1.125012,1.135545], checked 1.040917
[1.030739,1.059882], perft 1.004296 [1.002664,1.007821],
attacker enumeration 1.11337 [1.10874,1.12195]. Keep shortcut.
Restoring original public/private movegen dispatch (dispatch) reduced
perft latency to 0.949093 [0.945991,0.955342], render to
0.984853 [0.980895,0.988067], but worsened movegen to
1.023979 [1.016471,1.034761], make/undo to 1.015691
[1.011980,1.021089], with small parse and exact SEE flags. Do not
merge whole restoration. Actual local timed board binary text sections:
candidate 1872919 bytes, hq 1870055, dispatch 1595815
(14.79% smaller than candidate). Code size evidence supports targeted
inlining investigation, not proof of cause of every flagged cell.

[a5ddaa5bcc779ca9fd8e6fe6a036b61e0edbe066](https://github.com/itshak/gigachess-rs/commit/a5ddaa5bcc779ca9fd8e6fe6a036b61e0edbe066)
experiment/050-board-attribution [48403094231](https://github.com/itshak/gigachess-rs/actions/runs/48403094231)
four hosted same-source jobs, ARM64 Magic and hardware PEXT x64,
both hq/dispatch, 30-block A/A/B, exact witnesses and tests.
All running, no decision from hosted results yet.

0fd1e8d9d6f214e12a55a06486d6129a2af4e9ad adds two narrower
diagnostic arms: dispatch-min removes forced inline(always) on the
generic public wrapper without reintroducing dead dispatch branches;
leaf-count outlines only the private depth-two perft leaf count,
retaining public count/movegen entrypoints. No production semantics
change or rollback. Local sequential build/test and timing submitted,
exact 7bc09498 control, isolated target roots, evidence directory
/home/debian/worktrees/gigachess-050-remediation-perft-minimal.
Do not accept merely on local perft improvement; all cells and
cross-platform follow-up required.

29af596a089d39d2c5df02a8582f4c500239c0be updates release docs to
reflect owner's permission for local development/profiling, retaining
hosted final acceptance, and adds actual unpacked archive strict
rustdoc broken links, all-feature doctests and all-target compilation
to package gate (GC050-014). Research and docs commits [skip ci];
new exact source/package qualification remains required before release.
No production runtime changes in this turn, no publication.


### Hosted dispatch attribution and disposable perft children

48398661430 completed package success, eleven timing failures,
one cancellation. 48403094231 completed 1/4 SUCCESS.
Restoring old dispatch on Linux x64 hardware PEXT passed every
same-source diagnostic cell, perft 0.862405 [0.861296,0.863693],
movegen 0.981837 [0.975643,0.985068], make-undo 0.950679
[0.947925,0.953502]. Trusted replay inconclusive. ARM64 Magic
perft 0.887249 [0.886373,0.887655], but checked replay
[1.024717,1.026797], complex SEE and pins flagged. This identifies
a substantial dispatch/codegen contribution, not full resolution
against published 0.4.1. Removing singleton-slider shortcut
worsened trusted replay about 8.8% ARM64 and 15.4% x64 PEXT.
Retain singleton optimization.

Local minimal dispatch experiment: remove forced inline on public
wrapper, perft 0.94388 [0.93393,0.94558], movegen 0.97423,
make-undo 0.97657. Parse and geometry adverse cells, including xray
1.07332; no universal merge. Private leaf count outline perft
1.02813 [1.02585,1.04457]; reject current form. Exact 35445-line
witness matched and both passed targeted correctness. All eight-block
local receipts saved under reviews/production-remediation-050/receipts/perft-minimal.

ab3799149ce1120d3548713be6be3f00c1a80b1a adds two new private
perft-only diagnostic alternatives: copy-child eliminates unused
undo on a disposable board; grouped-child additionally resolves
source role once per target group and reuses existing ordinary
child constructor, with canonical promotion/castling/EP fallback.
Public transitions/cache contracts unchanged. New checked full-state
count oracle tests special starts, deterministic continuations and
parent Board96 immutability, plus existing perft and Chess960
vectors. Local separate-target study submitted, raw evidence path
/home/debian/worktrees/gigachess-050-remediation-perft-child.
No performance acceptance until complete.

69e33fc56024063e67c7d2ae26708326561ff027 branch
experiment/050-package-contract independently exercises strengthened
actual archive package verification, strict rustdoc, doctests,
all-target compile, reproducibility, MSRV consumer and dependencies.
No timing waiver or publication qualification substitution.
No runtime changes on integration branch since 7bc09498.


### Selected dispatch recovery and completed package-contract qualification

48408171994 (69e33fc5) completed package diagnostic SUCCESS:
actual archive reproducibility, strict all-feature rustdoc, doctest,
all-feature/all-target compilation, selected packaged integration
suites, Rust 1.88 consumer and dependency checks. This qualifies
the packaging workflow on that source, not the final archive of a
later runtime revision.

Disposable child experiments completed and passed all targeted tests,
including the checked count oracle and established exact witness.
Both are rejected: copy-child perft 1.007560 [1.002280,1.009961],
grouped-child 1.049071 [1.045181,1.051674] relative to recovered
7bc09498. Complete local receipts retained in perft-child/.
No private traversal algorithm change selected.

251be2479f586ce07c5610fd2e8c8f65f30ea809 selects the exact
previously tested dispatch-source/src/board.rs, byte-identical to
the local isolated dispatch variant. Preserve all reviewer geometry,
SEE, singleton-slider, streaming and compact witness improvements.
Restore public/private dispatch boundaries, including historical
constant-disabled branches in that narrowly selected region to
reproduce the measured source. Further cleanup remains subject to
qualification. The original 7bc09498 recovered runtime and a4e5b5e7
previous release candidate remain immutable controls. No merge to
main. New permanent tests/perft_count_oracle.rs and explicit hosted
platform/package execution. All prior adverse cells retained.
[Exact correctness 48409711114](https://github.com/itshak/gigachess-rs/actions/runs/48409711114)
and [full release 48409712411](https://github.com/itshak/gigachess-rs/actions/runs/48409712411)
submitted for this exact revision. Candidate selection is not
acceptance; compare all 276 cells against published 0.4.1.

Removed six completed, regenerable diagnostic Cargo target directories
from the three board-isolation/perft experiment evidence roots only,
after verifying exact saved board and geometry receipt copies,
source snapshots and copied executables. No other agent worktrees
or source removed. Free space increased from 5.4 to 9.0 GB.
Publication remains blocked until complete final performance receipts.


### Dispatch recovery result and targeted FEN admission optimization

251be247 [48409712411](https://github.com/itshak/gigachess-rs/actions/runs/48409712411)
at checkpoint: package and both Apple Silicon backend jobs SUCCESS;
nine platform timing failures, one Intel Mac Magic outstanding.
Correctness 48409711114 Linux/Windows passed, macOS cancelled and
specific job rerun requested. Do not count cancellation as acceptance.
No chess-output discrepancy reported in completed timing jobs.
The recovered dispatch substantially reduces perft regressions:
Linux x64 PEXT adverse interval [1.017332,1.021213] versus prior
[1.120582,1.123737]; Linux ARM64 Magic [1.000469,1.001902] versus
prior about 12.9%; ARM64 PEXT fallback [1.001091,1.002200].
Linux x64 Magic perft no adverse flag. Remaining notable flags:
Windows x64 PEXT parse-FEN [1.050022,1.083927], ARM64 checked
replay [1.021533,1.025033] Magic / [1.023410,1.025491] PEXT,
Intel Mac PEXT trusted replay [1.016672,1.062815], validated
captures [1.002038,1.167429]. Additional smaller movegen,
make/undo, rendering and exceptional SEE flags remain. Keep strict
gate; no threshold waiver or publication.

New isolated experiment/050-fen-single-pass exact
57a66b0a722627ed5e73ffc5a9c550e785acfe89
[48413579011](https://github.com/itshak/gigachess-rs/actions/runs/48413579011).
Replace multi-pass castling field detection/validation with a
single per-letter traversal using cached king coordinates and
home-rank rook masks. Preserve X-FEN outermost selection,
Shredder-FEN explicitly named rook, correct side, home-rank
admission, missing/duplicate right rejection, EP and other input
validation. Error wording/order can differ on invalid castling
metadata, no accepted-invalid cases intended. Four same-source
diagnostic jobs Windows/Linux x64 Magic/PEXT, exact 251be247
control, full output witness and 30-block paired timing.
New test exhausts 112 king/rook pairs across both colors,
both notations, duplicate/opposite rights, inner/outer rook choice,
off-rank and missing rook rejection. Initial test generator allowed
opponent king on a rook file (valid relaxed setup but unencodable
as playable Board96), corrected 413dca8c. Also fixed shallow
control retrieval by explicit exact SHA fetch in 57a66b0a.
Superseded jobs cancelled; corrected local tests 92/92 passed.
No performance claim until actual receipts. Runtime remains
251be247, experimental source not merged. No publication.


### Final bounded optimization pass and publication decision evidence

Owner requested one last optimization attempt followed by publication
preparation, rather than indefinite microbenchmark optimization.
The proposed practical budgets (not yet encoded as release policy)
are 2% for trusted/checked replay, movegen and make/undo; 3% for
other computational/perft workloads; 5% for FEN parse/render.
Correctness, soundness, allocation and format guarantees remain
strict. Real database workloads must not meaningfully regress.
Any exception above the proposed budgets must be explicit; keep
all original flags and exact package/witness/qualification gates.

251be247 full 48409712411 completed: package plus both Apple
Silicon jobs success; ten timing failures, no cancelled jobs.
All 276 individual measured cells recovered from hosted job logs.
26 lower confidence bounds exceed parity, 7 flagged point estimates
exceed proposed practical budgets, 4 lower confidence bounds exceed
their budgets: Intel Mac Magic attacker enumeration +11.36%
[+3.35,+23.46]; Windows x64 PEXT parse-FEN +6.64%
[+5.00,+8.39]; Linux ARM64 PEXT checked replay +2.46%
[+2.34,+2.55]; Linux ARM64 Magic checked replay +2.32%
[+2.15,+2.50]. Intel Mac checked/trusted replay and validated
captures also have adverse point estimates and wide intervals.
No averaging away or claiming insignificant regressions.
Correctness 48409711114 Linux/Windows success, macOS cancelled
again on retry; both exact Apple Silicon release configurations
passed their full release test suites. Cancellation is not a pass.

The broader single-pass FEN rewrite 57a66b0a/48413579011
failed all four same-source diagnostic timing jobs. Parse gains:
Windows x64 PEXT 2.23%, Magic 1.09%, Linux x64 PEXT 1.14%;
Linux Magic worsened 0.39%. Other flags including Linux PEXT
render-FEN [1.072825,1.114348], Windows PEXT pin pairs
[1.037814,1.060808]. Reject universal rewrite.

Final isolated experiment/050-last-pass exact
49b36a68365217aa0eaf4bbe8fdaf59f8411e959
[48418060893](https://github.com/itshak/gigachess-rs/actions/runs/48418060893).
Minimal FEN change skips orthodox-castling detection if rights
absent, skips redundant home-rank validation only when existing
fast path already proves both kings and exact corner rook.
No change to uncommon/Chess960 admission, malformed input,
EP or other guarantees. Exhaustive castling pair test retained.
92/92 targeted local tests passed.

Six matched hosted diagnostic configurations: Linux x64
Magic/PEXT, Linux ARM64 Magic, Windows x64 PEXT, Apple Silicon
Magic, Intel Mac PEXT. Preserve same-source 30-block strict
microbenchmark comparison with 251be247, full native witness.
Additionally real 300-game UCI corpus repeated to 3000 games,
checked binary replay hashes, SAN hash replay, SAN moves2 parsing,
position stats; exact full ordered outputs and normalized
minimum witnesses; three source arms published d7aa838,
control 251be247, final 49b36a68, matching Rayon 1/4 worker budgets
(both 0.5 arms with parallel feature), 16 randomized blocks
with A/A, raw samples and confidence intervals. Historical API
accessor adaptation only. Local same three-arm database pilot
also submitted in independent source/target dirs; no speedup
claims yet. This is the last planned optimization study.
Select best measured runtime, reconcile explicit release policy
and exact final qualification; retain protected publication
workflow. No publication/tag or relaxed gate yet.


### Final attempt local and hosted evidence; exact archive rehearsal

49b36a68 final-attempt 48418060893 at checkpoint three Linux
jobs completed with strict relative-to-251be247 timing flags;
Windows PEXT, Apple Silicon Magic, Intel Mac PEXT incomplete.
Local actual corpus comparison completed both 1/4 Rayon worker
budgets, all three source revisions byte-identical 37582 lines
SHA256 37596c313237004e4ad26d2f5d521697f7f27c24611d8dfb6f30d1a50ae77299.
Raw 16-block A/A receipts saved. Local control 251be247/published:
one worker hash movetext 0.737105, parse movetext 1.033779,
checked binary hashes 0.998929, stats 0.941750 (inconclusive);
four workers 0.763758, 1.035794, 0.996581, 0.997571.
New last-pass candidate/published one worker 0.744361, 1.038325,
0.996918, 0.954862; four workers 0.744654, 1.045645,
0.999351, 0.917281 (stats wide/inconclusive).
SAN encoding slowdown material but limited; document separately
from FEN parsing. Do not describe all database operations as faster.

Hosted control/published, 1 worker, Linux x64 Magic hash
0.689950, parse 1.005330, binary 0.994704, stats 0.980843;
x64 PEXT hash 0.699298, parse 1.016810, binary 0.970328,
stats 0.968765; ARM64 Magic hash 0.737915, parse 1.006959,
binary 0.996493, stats 0.973552. Four-worker hash ratios
0.687527,0.701990,0.738048 respectively.
Last-pass FEN parse gains against 251be247 Linux Magic 3.17%,
PEXT 0.61%, ARM64 1.00%, but Linux Magic xray [1.073046,1.090471]
and additional geometry flags; SAN encoding worsened ~1.7–1.9%
on Linux Magic/ARM64 in representative corpus. Provisional
preference for 251be247, final three-platform results pending.
No further speculative optimization.

ba99886f7ccc739e5bee3f6f9fe8cdc51a0f8d88
experiment/050-release-assessment
[48419888680](https://github.com/itshak/gigachess-rs/actions/runs/48419888680)
read-only publication rehearsal, exact checkout 251be247 and
qualification artifacts 48409712411. Verify 12 platform/backend
reports, all 276 cells, raw gate flags, exact source/backend,
full witness bytes and hashes, preceding test steps, package
archive integrity and exact reproduction; run cargo publish
--dry-run without registry credentials. This diagnostic does not
override strict release.yml or grant publication authority.
The owner-protected crates-io-release environment retains its
required itshak reviewer. No main modification or tag. Final
selection and explicit disposition of performance exceptions
remain before publication. Do not use a diagnostic success as
a successful strict prepublication run.


Exact-source rehearsal 48419888680 COMPLETED SUCCESS:
12/12 exact platform/backend correctness/witness receipts, 276
cells, 26 strict flags, four confirmed above proposed budgets.
All original failed timing outcomes preserved; archive reproduced
byte-for-byte, cargo publish --dry-run completed without upload.
Qualified 251be247 archive SHA256
5c203dc908a19451d351c1429373c31ba51517025138b068de6073cc17c7d9ed.
Windows x64 PEXT final-attempt completed: control/published
hash-movetext 0.686780 (1 worker) / 0.691185 (4), SAN encoding
0.967715 / 0.973270, checked binary hashes 0.957103 / 0.966670,
position stats 0.957678 / 0.983997 (both inconclusive).
Last-pass parse-FEN 0.986061 vs control, but pin-pairs
[1.070428,1.079750]. Four completed last-pass jobs now fail
same-source strict timing; two Mac jobs still in progress.
Recommend retaining 251be247 runtime and closing optimization
scope; explicit owner disposition of remaining timing exceptions
and corresponding exact-source release policy still required.
No publication or tag created.


### Owner authorization and protected publication initiation

Owner explicitly instructed "proceed" after recommendation to freeze
251be247 and accept documented performance trade-offs. All six final
attempt jobs 48418060893 completed with adverse same-source timing
flags; reject last-pass runtime. Final Mac corpus results: Intel Mac
PEXT control/published SAN encoding 1.095337 [1.056834,1.195897]
one worker and 1.120246 [1.076984,1.186646] four workers;
SAN hash replay 0.836268 and 0.822079. Apple Silicon hash gains
about 24–27%, other cells wide/inconclusive. Disclose additional Intel
SAN encoding regression in final protected approval and release notes;
no universal database nonregression claim.

d9edac004c8dd86b566535944141bdabb81dc531 main fast-forward
from 96444bb2, exact runtime remains 251be247. Only release
workflow and release-approvals/0.5.0.json/.md changed relative
to qualified runtime. One-version exception manifest pins source,
qualification 48409712411, successful assessment 48419888680,
all 26 exact timing flag ratios/intervals, archive SHA256
5c203dc908a19451d351c1429373c31ba51517025138b068de6073cc17c7d9ed.
Normal future strict gate retained. Release verification detaches to
exact source, revalidates all preceding correctness steps, 12 exact
witness receipts, flag list equality, package checksum/reproduction
and publication dry-run. Existing actor, main, tag, OIDC and
owner-protected crates-io-release environment remain mandatory.
Annotated v0.5.0 pushed, peeled target exact 251be247, annotation
object 7ffd545819a32857f64eb9e1dfd41954f31bcced.
[Protected release run 48425829542](https://github.com/itshak/gigachess-rs/actions/runs/48425829542)
submitted publish=true from main. No bypass or approval of
protected environment by assistant. Registry publication not yet
confirmed; wait for actual owner environment approval and registry
checksum/byte verification. ChessDB integration must use actual
published archive only after registry confirmation.


### Foundation archive qualification and registry-side authentication blocker

ChessDB 0.3.0 final candidate 2879b2fd22a09b9f7492a5b5eabc03b961f4824f
branch experiment/final-030-registry, exact GigaChess 251be247 archive
SHA256 5c203dc908a19451d351c1429373c31ba51517025138b068de6073cc17c7d9ed.
[48429584659](https://github.com/forceply/chessdb/actions/runs/48429584659)
8/8 SUCCESS: packager/workspace and six OS/architecture installed archive
tests plus Rust 1.88. Actual upstream archive was reproduced and verified,
not fetched from a published registry entry (upstream static URL returned
404). Publication is therefore still blocked. ChessDB main unchanged;
CHESSDB_PUBLICATION_ENABLED remains false.

GigaChess release run 48425829542: verification SUCCESS, user-approved
protected publish job 148739521702 FAILED after exact package reproduction,
during crates.io trusted-publishing token issuance: HTTP 400, no Trusted
Publishing configuration found for repository itshak/gigachess-rs.
Registry 0.5.0 absent. Configure the crate's Trusted Publishing GitHub
entry owner itshak, repository gigachess-rs, workflow release.yml,
environment crates-io-release, then rerun with protected approval.
Existing workflow unchanged. No alternative credential retry submitted.
No source or package defect indicated by this failure.

Prepared independent downstream compile preflight in
/home/debian/worktrees/chessdb-030-downstream-preflight, exact archived
GigaChess 251be247 and ChessDB 2879b2f, CBVault direct-start 16476fb,
PlyByte e107404, ScidVault 7890c29. Only disposable manifest versions and
path patches changed, never source worktrees. Compile diagnostic only,
not actual registry qualification; all-target/all-feature workspace checks
submitted sequentially. Existing native driver sources still reference
private-in-0.5 Square fields and constructors and old common versions.
Use actual compiler diagnostics for safe API migration, no compatibility
shims or production publication until final checks. Evidence per-driver
check logs and exit files in preflight root. No further publication
initiated pending prerequisite.


### Registry publication confirmed; per-crate authentication policy prepared

Owner configured Trusted Publishing for already registered crates and
requires ordinary Cargo token authentication for new crates. Owner removed
required deployment reviewers on GigaChess and CBVault. Existing GitHub
environments and branch restrictions retained. ChessDB environment has no
required reviewers. PlyByte and ScidVault have no existing environments.

GigaChess 0.5.0 PUBLISHED: release run 48425829542 attempt 3 SUCCESS,
GitHub release v0.5.0 published 2026-12-10T05:51:16Z, actual non-yanked
registry index checksum and independently downloaded archive SHA-256
5c203dc908a19451d351c1429373c31ba51517025138b068de6073cc17c7d9ed.
Exact qualified source remains 251be247. No additional runtime changes.

ChessDB 611facf corrected ten documentation files, 17 local links checked;
48437661700 8/8 SUCCESS. New a913f906c3a618217d4cbc083f96389dc08804e0
experiment/final-030-registry: existing core uses Trusted Publishing,
new exec/conformance use existing registry credential separately in
dependency order. Every per-crate invocation revalidates exact archived
receipts and predecessor registry identities; verify actual downloaded
checksum, independent registry-only family consumer before GitHub release.
No generic authentication fallback, no credential exposure. Requalification
48482914929 in progress at checkpoint (6/8 complete success).
No ChessDB publication or tag yet; explicit release dispatch, existing
publication enablement gate and native integration prerequisites retained.

Prepared isolated workflow branches, not final driver adoption or
publication: itshak/cbvault experiment/publication-auth-policy
01564437d839cea3b63fb5b105da85f1bf05d132 defaults existing registered
family to trusted; forceply/plybyte same branch name
d5709555aa6cf7d05559f2c80abb91c3073631f9 defaults the seven new Rust
crates to existing bootstrap registry authentication; forceply/scidvault
same branch name 0a2a156cd3d039e531c4e559b50b737a36dd469f adds prepared
registry-only release workflow with native exact-run requirements and
cross-platform package/MSRV qualification, token-only first publication.
Current ScidVault publish=false and Git dependencies retained, negative
eligibility test correctly refuses. All four modified YAML files parse;
Python release scripts compile. ScidVault workflow not positively
qualified or enabled. Keep independent driver acceptance requirements.
None of the driver preparation branches merged into main.


### Coordinated GigaChess 0.5.1 adoption request

Owner requested publication of latest GigaChess changes as 0.5.1 and
adoption by ChessDB and relevant native libraries. Published 0.5.0
remains immutable and verified. The completed post050 SEE candidate
e05d93d3 contains direct FEN piece-byte lookup, reuse of already
validated SAN admission in movetext replay, and no-recapture SEE
termination. It passed correctness and 35,445-line witnesses, but
48679629854 had 20 adverse cells against 0.4.1. The isolated event
probe 4f0b02af is not integrated because of additional SEE regressions.

GigaChess experiment/final-051-registry initial c8509bd2 superseded by
76dab009047e4e852b204f230fa4eb25ac49e82c (artifact name correction).
Both contain same runtime; version, lock and release documentation
updated; exact 0.5.1 qualification against actual published 0.5.0
source 251be247 rather than 0.4.1. 48727965020 cancelled after package
passed because output artifact label retained 0.5.0. Corrected
[48728414906](https://github.com/itshak/gigachess-rs/actions/runs/48728414906)
package SUCCESS, actual artifact downloaded and checksum/VCS verified:
22c969da2e614fc4d78290ac210ccd406aa9c7d739896bdca9e9d16819118c5c.
Strict 12-configuration timing gate unchanged, previous version-specific
0.5.0 exception not extended. First completed ARM64 PEXT-enabled
fallback job 149791532860 failed: ordinary move SEE 0.876948
[0.875076,0.878441], validated capture event [1.112421,1.117250],
render FEN [1.032949,1.042538], smaller make-undo/checked/attacker flags.
No publication/tag/main update; further receipt assessment required.

ChessDB 0.3 exact previous 0.5.0 foundation a913f90 preserved,
general CI 48724540730 8/9 success; only native harness failed old
chessdb ^0.2.1 resolution. Isolated experiment/adopt-gigachess-051
0f6affb7c8c676a7198ef985cf5fd9ca71cc7c3c updates all three manifests,
actual archive lock checksum, staged registry workflow, release
verifier, docs, downstream pins; no common runtime code changes.
New eight-job archive qualification 48729177424 and staged source
native integration 48729177644 submitted. Diagnostic staged path
is explicitly not registry-only final integration.

Isolated native migration branches experiment/adopt-gigachess-051:
CBVault 93d2d80f20944b1ec37df0a64d99acaeb4696658 from publication
policy/qualified archive branch, ScidVault fc3e6346b1c4410cb88c26e8fc5ee736d18c5f1d
from phase1 publication policy branch, PlyByte 77c6dd4b346c0269262a3698892831004b6552a2
from publication policy. Updated active version demands and temporary
exact source overrides; public Square constructor/accessor migration,
typed errors for invalid raw coordinates, canonical paired consumer.
Stale prior locks retained explicitly until diagnostic resolution;
do not publish these development manifests. No original worktrees,
historical research harnesses, ScidVault Room2 branches, application
production dependencies, or main branches modified. Final registry-only
locks, cross-platform native acceptance, CBVault consolidation and
application adoption remain separate. All substantial tests/benchmarks
submitted on GitHub-hosted CI.


### GigaChess 0.5.1 published; ChessDB final native integration established

Owner approved proceeding with the documented patch-release trade-offs.
Exact 76dab009 qualification 48728414906 completed: 174 improved,
39 adverse and 63 inconclusive cells vs published 0.5.0. All twelve
35445-line native witnesses match; all preceding correctness steps
and exact package verification passed. Full paired artifacts recovered.
Ordinary move SEE median reduction 6.4–16.4%, promotion move SEE
14.6–28.2%, FEN parse 11.3–29.6%. Principal adverse cells:
ARM64 PEXT fallback validated events +11.54%, Linux x64 Magic checked
replay +8.74%, Intel Mac Magic xray +8.64%, Linux x64 Magic xray
+6.17%, Linux x64 PEXT trusted replay +3.42%. Apple Silicon PEXT
fallback trusted replay +6.44% point estimate inconclusive.
No assertion of universal improvement.

Main 00e6f88de63334d4bcafa4814c63064afcce2835 adds exact
version-specific 39-flag approval and release notes only relative to
qualified source. Tag v0.5.1 points to exact 76dab009.
[Release 48780409348](https://github.com/itshak/gigachess-rs/actions/runs/48780409348)
SUCCESS: verification, dry-run, Trusted Publishing and byte parity.
Published 2026-12-11T12:15:00Z. Registry index non-yanked and separate
archive download SHA256
22c969da2e614fc4d78290ac210ccd406aa9c7d739896bdca9e9d16819118c5c
matches qualified bytes. Published 0.5.0 remains unchanged.

ChessDB exact 67f8acfa23d9ea201760db11d12b3498d3ad1d26
after correcting PlyByte native square accessor uses GigaChess 0.5.1
throughout all three foundation manifests. Staged archive 48729435871
8/8 SUCCESS; exact all seven platform receipts independently verified.
Staged native integration 48729435891 SUCCESS: 248 passed, three ignored
(sum reported test groups: CBVault 137, PlyByte 42, external paired
consumer 5, ScidVault 64).
Use the per-group actual log counts rather than any rounded total.
Registry-based general CI 48780788979 at checkpoint native integration
SUCCESS, eight of nine jobs complete success, Intel Mac contract running.
Native source pins: CBVault 93d2d80, PlyByte 5c7c8a0, ScidVault fc3e634.
This qualifies integrated source contracts with published GigaChess,
not final registry-only driver releases. Development overrides and
stale committed driver locks must still be removed during their release
qualification.

Qualified foundation archive SHA256:
chessdb 8dc8570d6766b9c954cf18e99d34c6880c100d51e196e4866048b5ee8562e5b1
chessdb-exec 0ec604c0c03a809bf29b3d0b9999536114c7899fac481ade2c4747a8925a3d90
chessdb-conformance 784eedf6658fa26e519c9251253f1f5e6286f34693635b74d59f9c2db8ccf997
Prepared history reconciliation 858e2bc8e038c82f2a4796690b0593611427ae9a
on experiment/030-publication-integration. Both original main
b9e68bb and 67f8acf are ancestors; tree identical to exact qualified
source (163959e31996f00acde1abd4539ea56d275469de). Preserve tag identity
as 67f8acf when publishing. At this checkpoint no ChessDB tag or
publication; main still b9e68bb and existing enablement variable false.
