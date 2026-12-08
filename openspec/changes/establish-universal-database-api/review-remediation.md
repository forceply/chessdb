# Approved independent-review remediation

Owner approved the B+ architecture and repository move on 2026-12-08.
This is a continuation of establish-universal-database-api, not a new
storage-engine investigation. Starting evidence: adfec51047fd93dd0f91c7eab3cf8ca5cac40cb9.
Independent review: F-01 through F-22, submitted 2026-12-08.

## Architectural decisions

- ChessDB portable contracts, independent execution algorithms, and
  conformance tooling are three crates in one workspace. No dependency from
  core to execution/conformance or concrete engines. No public duplicate
  query model or compatibility aliases. Reusable semantic primitives may
  remain in core when they are not execution orchestration.
- GigaChess alone owns chess rules, Board96 and moves2. Rayon is optional.
  Existing parallel-default consumers retain their behavior, while ChessDB
  does not enable that feature.
- Session contains only identity, consistency, snapshot and capability
  discovery; independent browsing, owned record access, borrowed header,
  borrowed mainline, variation and other profiles bind to Session.
  No mandatory From<record::Error> bound on a minimal session.
- One canonical metadata fact per concept. Distinguish invalid authored
  records from faithfully preserved native undecodable facts. Native
  physical storage codecs and idempotency digests must be independent of
  public Rust/serde evolution.
- Keep driver-native execution authoritative. Compare heap ranking, compact
  cursor binding, cancellation polling, projection demand, provenance
  storage and hot/cold metadata representations before accepting defaults.
- Native mutation and staged creation are independently qualified contracts.
  No mandatory PGN intermediate, dynamic dispatch or artificial transaction.
- Keep opening books and repertoire outside the current change.
- No freeze, production merge, tag or release until every review disposition,
  exact coordinated performance and correctness gate and focused independent
  re-review is complete.

## Finding disposition and current state

| Finding | Approved action | Initial checkpoint state |
|---|---|---|
| F-01 | Private versioned PlyByte binary codec; explicit stable hash domain | Open |
| F-02 | Compare compact prefix, separate supplement table and hybrid; avoid unconditional allocation | Open |
| F-03 | Independent minimal Session/Database and optional RecordBrowse/RecordRead | Implemented in common prototype; native adoption open |
| F-04 | Independently bounded session-scoped borrowed header/mainline/variations | Implemented in common prototype; native adoption open |
| F-05 | Resolve every retrieval regression; add allocation counters | Open |
| F-06 | Three crates, optional GigaChess parallelism, remove active-lanes | Conformance separated; optional parallel graph proven; execution separation open |
| F-07 | Native sort constructors; qualify heap vs map | ID constructor implemented; typed remaining sorts and heap open |
| F-08 | Compact canonical digest, lazy/prepared binding; no unnecessary clone | Opening stats match avoids clone; cursor work open |
| F-09 | Remove duplicate metadata authorities; add award field/predicate | Open |
| F-10 | Calendar and text/ECO validation; preserve undecodable facts explicitly | Calendar validation corrected; other redesign open |
| F-11 | Explicit header demand policy, generic visitor errors, compiled demand | Open |
| F-12 | Single cancellation contract, cheap never-cancelled token, operation scoping | Open |
| F-13 | Native header facts parity and borrowed text | Open |
| F-14 | Remove duplicate public APIs and cross-driver production dependency | Open |
| F-15 | Driver-local legacy date wire codec | Open |
| F-16 | Source-neutral coverage and native typed receipts | Open |
| F-17 | Separate membership selection from evidence request | Open |
| F-18 | Repin SCID and benchmark provenance layout choices | Open |
| F-19 | Generic typed stream/writer transfer; independent staged creation | Open |
| F-20 | Canonical driver identity; optional source probing | Open |
| F-21 | Native diagnostics outside portable core | Open |
| F-22 | Full tail verification; retire lossy research projection and dead path | Open |

No finding is declared finally closed until the native consumers and
independent review confirm the new implementation.

## Initial implementation evidence

- GigaChess 7b7af54f711115891942050d6fb1c477053410dd on
  implementation/chessdb-optional-parallel. Both default and no-default
  library suites: 60 passed each. Minimal normal dependency tree only
  arrayvec. Sequential and parallel semantic tests pass; full paired
  performance and portability remain open. Existing compiler warnings
  in the GigaChess baseline were not changed.
- ChessDB a63449469e416e5e06eab07ee16f9f45e5b12de6:
  split session contracts, independent profile tests (aggregate-only with
  a native error type, borrowed-only with bounded associated views),
  native ID sort constructor, no-clone opening selection matching, and
  calendar validation. 80 full-feature tests and strict Clippy passed
  before the workspace dependency repin.
- ChessDB 143bd01be56a8e150f8cfae15c9f84623fb90341:
  separate chessdb-conformance crate; nine independent fixture tests and
  standalone generic consumer pass. No core normal dependency on it.
- Exact optional GigaChess patch: local workspace full-feature 80 tests
  and no-default 57 tests passed on Rust 1.88. Normal dependency tree:
  gigachess -> arrayvec; unicode-normalization -> tinyvec.
  No rayon/crossbeam. This is a workspace-local patch, not a published
  dependency graph. A future registry version is required before packaging.
- Branch-specific six-platform workspace CI intentionally does not assert
  old downstream integration or packaging: the new contract signatures
  break the previous pins. Those gates remain required, not waived.
- Native CBVault/PlyByte/SCIDVault, PlyBridge and BlindBase adoption has
  not yet begun for this revised session contract.

## ForcePly transfer gate

Target: https://github.com/forceply/chessdb. Do not create a second repo
or replace history. Transfer the existing repository when coordinated
pins are ready and before publication. Check organization permissions
and destination availability, record the repository ID before/after,
preserve tags, releases, issues, PRs, license and attribution; verify
branch protection, Actions environments/permissions, secret availability
without exposing values, package links, webhooks and release automation.
Update current canonical URLs in manifests, docs, CI, package scripts,
all active worktree remotes and downstream dependency/lock pins.
Preserve historical immutable evidence links and format/schema identities
unless an independently versioned semantic change is required.
Verify clean checkout and registry-only packaging from ForcePly.
Publication workflow must require github.repository == forceply/chessdb.
Do not assume the organization transfer has already happened.

## Execution boundary checkpoint

- Windows checkout failure was caused by historical GigaChess benchmark
  paths. Corrected CI run 48022252423 passed all six platforms and MSRV.
- b781e09490c4d123d773c723952f15cb51b6a0fa separates chessdb-exec,
  removes reference-execution and active-lanes, moves compiled board,
  material, annotation and replay algorithms and bounded selection out
  of portable core. Separate execution-only EvaluationView keeps annotation
  evaluation off MetadataView. PreparedPage validates once without exposing
  private cursor layout. Run 48024061169: six platforms and MSRV passed.
- Independent paired ranking qualification and native-key experiment:
  execution-boundary-study/README.md and raw receipts. The heap experiment
  was rejected as a universal replacement. Canonical native key constructors
  and mode-free MatchCount restore isolated flagged cells. Retain as
  experimental, not release-qualified. F-06 architecture implemented;
  packaging, native adoption and performance remain open.

## Canonical exact-position bitboards (ScidVault transfer finding)

Add generalized ExactPosition::piece_bb(Color, Role) as an additive
remediation candidate. No new key layout contract or reachability
abstraction. Isolated pawn and dynamic piece extraction improvements,
all twelve masks checked against GigaChess and historical key oracle.
Old-pin SCID local native comparisons preserve results and certification;
two non-reproducing timing flags remain unresolved, so no native
performance acceptance or production repin. Full evidence:
exact-position-bitboard-study/README.md. Prior remediation
run 48025528099 passed all six platforms and MSRV before this addition.

## Owned metadata layout experiment

F-02 scalar-inline, cold boxed payload prototype 8cb793591877004a76436caa8ad8bff2edc08d64.
Full core tests and strict Clippy passed. Allocation and latency
benefits for scalar-only/rich imports, but bare logical records grow
40 bytes and bare bulk flags a 7.72% regression; repeat median +5.89%
with interval including parity. Do not promote this layout or
serialize it into PlyByte. Preserve baseline and all scalar facts.
See owned-metadata-layout-study/README.md and raw evidence. Private
physical codec and canonical metadata authority remain release gates.

Accessor workspace CI 48028710261 passed all six platforms and MSRV.
Native timing qualification remains open as documented.

## Canonical metadata and ScidVault follow-up

Owner/ScidVault feedback: native physical representation, borrowed
interchange, and owned records remain separate. Do not adopt universal
inline expansion. Sparse rating coverage must distinguish supported
missing from unsupported, with malformed facts and origin preserved.
Canonical metadata query/owned and header demand candidates:
64a310f, 44928d0, 00b0709, 8b05986; isolated, not promoted pending
performance. See canonical-metadata-study/README.md for exact evidence.
Generic ranking/count flags remain; specialized native keys/count
remove significant flags in isolated repeats. Compact optional box
preserves bare size but has bare-stream and rare-allocation concerns.
Native diagnostic SCID per-record borrowed/owned parity 1315 accepted,
24 identical strict rejections, zero borrowed allocations; whole-record
borrowed conversion remains open. Do not accept the candidate, repin
production or change physical codecs yet.

Accessor evidence-only run 48030460832: six jobs succeeded, mac-arm64
cancelled. Previous source qualification 48028710261 remains successful.

## Optional metadata follow-up and typed transfer

Single-outer-box E rejected: bare +8 bytes and scalar-stream flag.
F inline-single-rating/inline fact access preserves bare size and
eliminates rare extra allocation in synthetic workloads; all 12
paired intervals below baseline. Native SCID full retrieval and
borrowed metadata parity preserved, native latency inconclusive.
Typed source/sink errors implemented for header, owned stream and
borrowed provenance. No complete borrowed record stream or native
repins yet. Evidence in metadata-layout-followup/README.md.

PlyByte private compact supplemental codec (experiment branch,
164b455) materially reduces real LMDB supplemented row footprint,
keeps previous physical row read path and exact facts. Native 5k
diagnostic has seven negative intervals and two inconclusive cells.
Extended-row codec, old serde dependency, stable mutation hash
and full integrity gates remain open. No production format change.

Evidence checkpoint 1e5575b: all six platform jobs and MSRV passed
in run 48034842687, superseding the cancelled macOS job. Latest
typed-transfer and metadata source still needs separate qualification.

## Integrated provisional metadata candidate

implementation/metadata-review-candidate consolidates the measured F
layout, canonical query/owned facts, header demand and typed transfer
source, with the current evidence branch. This is a coherent downstream
development pin, not an accepted review-ready or production graph.
The previous implementation/review-remediation source remains intact.
No release or old API compatibility aliases. Dedicated workspace CI
runs for both branches; old downstream/packaging workflow is excluded
from this provisional branch until its pins and package checks are
updated. Those acceptance gates remain outstanding.
