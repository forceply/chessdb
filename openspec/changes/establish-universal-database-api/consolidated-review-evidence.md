# Consolidated candidate — 2026-12-08

This is a pinned integration checkpoint, not API freeze, release clearance or
a completed independent review. Supersedes older source and test receipts
where explicitly stated. Older receipts remain evidence of experiments.

## Source pins

| Repository | Source revision |
|---|---|
| ChessDB | e129543eaa1038871066cfd609203b9af9990a0f |
| CBVault | 4a5c5f964a97558385c9fdf91a99e559b80f6751 |
| PlyByte | 3d693fd050100fc1d48f075656c032df98e43b2d |
| PlyBridge | 13bbf38c037e2181ea10fb5dbcaf14963d506013 |
| GigaChess | Registry 0.4.1 |
| Independent SCID experiment (older common pin) | da8bec74b4002a63351781519f3a72dc86c68748 |

All four coordinated libraries are on isolated review-consolidation
branches. The source revision, rather than the latest moving branch, is
the unit of review. Benchmark workflow-only commits are CBVault a3b1da7
and PlyByte de40562. No publication or production adoption.

## Architecture disposition

* Core: portable logical records, identities, scoped access, errors,
  metadata facts, selection and typed semantic query vocabulary.
* Independent profiles: indexed headers, borrowing, streaming, search
  pages, witnesses, counts, opening operations and durable mutations.
  Unsupported operations fail closed; support for one profile does not
  imply support for another.
* Optional execution: reference-execution enables the general reference
  evaluator, replay and collectors. Native engines may implement the
  same semantics with their own index plans. Minimal consumers can build
  without it. Reference-execution remains enabled by default for now;
  this default is still a review decision.
* Driver-private: physical layouts, compact codecs, native entity IDs,
  indexes, maintenance, proprietary facts, archives and book formats.
  Native scratch, borrowing and dispatch are preserved. No mandatory
  boxed iterator, PGN intermediate or per-record dynamic dispatch.
* Explicit extension boundary: negotiated versioned schemas and payloads,
  with exact query-tree validation and cursor binding. Unknown extensions
  do not execute or silently degrade into standard predicates.

## Semantic metadata changes

Header.result is the sole Fact<Score> authority. Score has WhiteWin,
BlackWin, Draw, BothLost and Unfinished. Missing, undecodable and
unsupported are fact states, not result values. A PGN asterisk is not
proof of a currently unfinished game. AwardMethod is supplementary:
NonForfeit or Forfeit, with the same fact states. A known award method
requires an awarded result. No bye or participation inference from a
native result code. Ordinary Elo has one owner in Header. Additional
rating kinds cannot duplicate it. Supplemented full-move facts and legacy
reported moves cannot contradict one another.

CBVault now produces tournament date, award and source-count precision
in the owned logical exchange path, not in ordinary native decoding.
Classic count 255 is saturated; modern count precision remains unspecified.
Native code 7 does not imply a known award method. Some selected-header
queries do not yet advertise the new facts; owned-record support is not
evidence of header predicate support.

PlyByte retains byte-identical legacy facts where representable. The
supplemented wire representation retains a compact legacy prefix and
appends versioned supplemental data. Indexed decoding may skip an
unrequested tail, except where uncertain text requires full decoding.
Full extended rows retain facts not representable in the old layout.
The experimental P0LAB07 marker prevents old readers from treating
extended data as old format. It is monotonic across maintenance. A new
mutation hash domain distinguishes the new canonical representation.
Existing idempotency digest and legacy bytes are unchanged.

The new row representation is not yet a frozen durable wire schema:
public serde evolution must be separated from physical codec evolution
or explicitly versioned. Supplemental ordinary reads, independent
non-Elo ratings and metadata projection need broader performance and
capability qualification. Legacy research-only filters must be audited
for unsupported extended facts. Corruption in skipped supplemental data
is checked on full decoding/verification, not necessarily in an indexed
scan. Date corruption, portable rating range and provenance lifetime
remain review questions. No claim of complete preservation of all
proprietary facts.

## Completed evidence

* ChessDB: 78 full-feature tests; 58 minimal-plus-serde tests; six-platform
  correctness, MSRV and downstream CI at common source
  https://github.com/itshak/chessdb/actions/runs/47953662116 .
  That run uses earlier native pins. Updated pin CI is required.
* Compiler-resolved API inventory: all ten modes successful, including
  default, no-default, all and all nonempty subsets of the three named
  features. See consolidated-compiler-receipt.json. Rows include aliases,
  generated impls and trait items; not unique manually authored functions.
  The compiler inventory is not completion of the item-by-item ownership
  ledger. Reproduce with Rust 1.88.0 and ci/public-api-inventory.py.
* CBVault: 36 targeted native tests passed at 973e17a; final change to
  4a5c5f9 updates common validation pin.
* PlyByte: 24 native unit, 12 canonical API, 26 preview, five paired
  cross-driver consumer tests; strict Clippy passes. Correctness CI
  https://github.com/forceply/plybyte/actions/runs/47954253260
  and workflow-only revision run 47954781945 passed.
* Extended metadata transaction test proves the specified SCID-style
  extended ECO, USCF rating, wrapped count, forfeit, unknown text and
  multiple provenance payloads through rollback, idempotent retries,
  index maintenance, compaction and read-only reopening.
* PlyBridge: 15 conversion integration tests passed on the exact
  coordinated pins, including native conversion of both ChessBase
  generations, strict loss refusal, staging cancellation and receipts.
  Product/GUI CI not yet verified for this pin.

## Performance: evidence and blockers

The earlier native date specialization removed 47.67--79.33% of median
latency across the eight generation/tier cells with exact result
fingerprints. However the same candidate had random move retrieval
slowdowns. Source-identical dependency rebuild controls also changed
latency; isolated decoder controls distinguish layout/code generation
effects from semantic execution costs. This is evidence for diagnosis,
not a performance waiver. The independent SCID borrowed-view workload
still showed +4.62% latency on its earlier optional-feature experiment.

New exact paired native qualification:
* CBVault four tiers:
  https://github.com/itshak/cbvault/actions/runs/47954777757
  baseline 42a131ad0b3471a8b52481f975e86214a5ba8dae .
* PlyByte four datasets:
  https://github.com/forceply/plybyte/actions/runs/47954782061
  baseline 66aa8144ade60860671e813484295282f6f03874 .
  This measures existing schema/opening workloads, not the cost of
  full extended metadata rows on every operation.
Both dispatched; do not treat workflow submission as a benchmark pass.
Full per-operation evidence, new-row overhead and allocation parity,
and unresolved retrieval regressions still need measurement. Prior
correctness and earlier benchmark results cannot substitute.

## Before issuing the owner-mandated review assignment

- Close the semantic item ownership ledger against this compiler inventory.
- Finish native profiles and fail-closed capability audit; document any
  intentionally deferred profiles rather than advertising partial support.
- Record actual paired benchmark results, including nonregression
  investigations and separate extended-row costs.
- Run isolated BlindBase GUI/MCP adoption and pin the evidence.
- Verify exact downstream and consumer CI; collect remaining portability
  and durable wire/registry checks.
- Prepare immutable reviewer instructions and challengeable evidence,
  without treating architectural endorsement as release qualification.

The independent-api-review-gate.md is still authoritative.

### First completed paired results

See consolidated-partial-performance.json, a compact derived index of
the raw artifacts in the two cited runs. Three CBVault tiers (60 cells)
and two PlyByte datasets (32 cells) were downloaded and inspected.
All completed paired outputs retain exact benchmark signatures.
The remaining scale/personal results are not included in this snapshot.

CBVault: date latency reductions 48.73--76.51% in these completed
cells. Random moves smoke classic +3.32%, modern +5.13% (modern A/A
+3.13%); standard classic selective +5.13% (A/A +0.67%).
Owned logical read medians +0.33--1.37% with additional metadata.
Other positive intervals are retained in the JSON. These are flags
requiring diagnosis, not accepted tolerances.

PlyByte: 100k Reference paired medians -1.10% to +0.47%.
25k Reference either/count reported +15.94%; the three arms' median
timings are 1.840, 2.224 and 2.239 ms (A, A2, B).
Identical baseline arm A2 is also substantially slower in absolute
median. Internal median wall times 1.963, 1.976, 1.997 ms, all examine
1250 candidates, match 680, with no move reads or replays. Candidate
collection and ranking counters match. This is inconclusive rather
than evidence of a 15.94% additional algorithmic cost. It requires
repeat on a controlled runner, with comparison of the inner and outer
timing distributions and A/A controls. No work-counter or performance
waiver. Exact extended row benchmarks are still absent.


## Hosted-only qualification directive (2026-12-08)

The owner requires all tests and performance experiments on GitHub-hosted Actions. Prior local diagnostics cannot qualify any gate. The current CBVault adoption checkpoint is 3129d63563507068f1144b71543480c837f6405b (hosted run 48099178172). It includes two independent 30-pair repetitions of all four public corpus tiers, canonical logical-fact parity, allocation accounting and explicit regression flags. Native decoder diagnosis is isolated at bf7eb104e0b4c382e4df5e49f143e4127788869a (run 48099997788). PlyByte private supplemental codec checkpoint 791177b7a588a6dd877d661df732cf19ff6a7ed5 uses hosted correctness run 48099662165 and new paired codec workflow 48099660595. These are experiment revisions, not coordinated dependency pins or acceptance. The current common checkpoint remains 4824d4f28e882f6aa26b9aeaaebc5ece69d97860. Do not declare the review gate closed.
