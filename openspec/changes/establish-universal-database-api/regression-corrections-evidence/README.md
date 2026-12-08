# Native regression investigation — 2026-12-08

Status: correction candidates, **not a zero-regression certificate or review-entry clearance**.
No change to the integrated source pins, release, main branches or public ChessDB signatures.
All artifact payloads here are compressed copies of hosted benchmark reports, not synthesized timings.
See manifest.json for uncompressed hashes and run identity.

## Evidence and attribution

Original consolidated paired qualification: CBVault run 47954777757 (80 cells)
and PlyByte run 47954782061 (64 cells), completed with exact result fingerprints.
Timing regressions are independent of correctness success.

The earlier source-identical native rebuild experiments in optional-execution-experiment.md
show that changing the common dependency can change whole-worker latency with unchanged
native source. The isolated decoder comparison did not reproduce the same slowdown.
This supports build/link/code-layout sensitivity, but does not prove a specific
microarchitectural cause. Do not ascribe every residual to noise or the common API.

CBVault ranked baseline 42a131ad0b3471a8b52481f975e86214a5ba8dae;
unchanged consolidated control 4a5c5f964a97558385c9fdf91a99e559b80f6751.
The four-arm experiment compares A and A2 (identical baseline binary),
B (correction candidate), C (consolidated control), randomized paired
process trials, 30 repetitions, verified public fixtures, identical result signatures.
Each candidate has its own run; do not pool incompatible source revisions.

| Candidate | Run | Change |
|---|---|---|
| 1850653ae803988f6f209b4ec7091491224fa738 | 48006769173 | Moves-only concrete sink and fused rating predicate |
| a78befac97d29981fe6abffedbea253b33df0d4f | 48007196284 | Reuse validated header in logical exchange; cached standard start |
| d81f852bfbc2476d799aa32e3c1bbe8d29693240 | 48008304237 | Also rendered PGN directly, raw active-game count, native score page |

All commits are reachable on experiment/universal-native-regression-corrections.
The correctness workflow wrapper fe892bb9a81efc1ebc6ecd1bc33af650dea47555
uses the same latest native source. Run 48008471832 passed all six platform
check-and-test jobs and naming/dependency checks; fuzz was still running at capture.

## Corrections

* The complete moves-only path has no key/predicate state and no unnecessary
  standard board copy. It still walks and validates variations. Keyed and
  early-stop paths are preserved.
* Simple native rating conjunctions dispatch once to concrete predicates.
  Both orderings, native rating boundaries and worker counts tested against
  generic filtering; the modern path filters before wrapping headers.
* Logical exchange reuses the validated native header for metadata, variation
  traversal and annotation resolution. All validation remains in place.
* Single-record PGN returns a copy of the already-valid rendered String instead
  of a copied byte vector followed by a redundant UTF-8 validation. Streaming
  writer behavior remains a single write of the rendered bytes.
* Active-game count uses validated native fixed-size record windows and bit
  tests, without per-record header materialization. Exhaustive flag/kind tests
  cover classic and modern encoding.
* Exact ID-sorted games-only score pages use the same specialized scalar
  execution as date pages, with complete query validation and cursor binding.
  Missing, undecodable, both-lost and forfeited results retain their semantics.
  Other scopes/sorts/expressions retain generic fallback.

Focused tests and strict Clippy passed at each implementation step. The
moves-only/rating pin passed 75 library and 19 modern tests (one ignored library
test); header reuse passed 130 targeted tests; PGN correction passed 32 focused
tests; count correction passed two exhaustive tests and 94 library/modern
tests; score correction passed 25 game-data tests. Full platform test matrix
is separately identified above.

## Observed results

Run 48006769173: single-worker selective filters improved 15.24–46.86%
across all eight tier/format cells; small-fixture random moves improved,
but classic scale random moves remained +2.39% (CI +0.59..+3.65%).

Run 48007196284: header reuse reduced logical-owned latency in several cells,
but classic rich remained +0.61% (CI +0.33..+0.91%). Modern scale random
moves remained +2.15% (CI +0.95..+3.13%). PGN and score regressions persisted.

Latest run 48008304237, smoke/rich/standard artifacts at capture:
score medians improve 46.06–71.02%, date 47.10–77.11%, count 1.81–31.46%.
Classic PGN is near baseline or faster; modern smoke PGN +1.81%
(CI +0.91..+2.48%), standard +0.98% (CI +0.48..+1.82%).
Modern smoke random moves +1.33% (CI +0.30..+2.50%).
Classic rich logical-owned +0.50% (CI +0.24..+0.75%).
These are unresolved cells, not an accepted tradeoff for faster search.
Scale artifact pending at capture. Passing workflow status means fingerprints
and execution passed, not that latency passed.

## PlyByte controlled repetition

Benchmark-only revision ea09286aec2b2a1dbdcc5c7e3385ea667c00077e
on experiment/controlled-opening-regression-repeat, native source remains
3d693fd050100fc1d48f075656c032df98e43b2d. Baseline
66aa8144ade60860671e813484295282f6f03874. Run 48007209818 passed both tiers;
correctness run 48007209899 passed. Same worker body with only baseline
date-constructor adaptation. Forty randomized paired process blocks with
nine calls each; bootstrap over process-block median ratios, not nine
independent samples. Exact result identity on every measured call.

25k Reference either/count: prior +15.94%, repeat -0.47%
(CI -0.593..-0.188%, A/A -0.04%). Large original slowdown not reproduced;
no specific external disturbance has been proved. All 16 median changes
-2.14..+0.46%; no CI wholly on regression side.
100k Reference: all 16 median changes -3.24..-1.19%; all CIs below one.
This is diagnostic evidence, not coverage of the complete required matrix.
Extended physical metadata rows and allocation/IO effects still need
dedicated paired coverage.

## Other review evidence

Updated consolidated ChessDB CI run 47955559105 passed; PlyBridge
product 47955164098, correctness 47955163940, GUI smoke 47955164008 passed.
Extended desktop interaction 47955163978 failed; not yet diagnosed.
The consolidated source set remains the previous pin until native
corrections qualify and are integrated. API ownership disposition,
capability audit, durable physical codec decision, and isolated BlindBase
adoption remain open. No independent reviewer assignment yet.


## Subsequent scale and correctness results

Run 48008304237 completed all four tiers. Its scale artifact is included
in the manifest. The candidate d81f852 has exactly one scale cell with
a wholly positive paired latency interval: modern random PGN +0.89%
(CI +0.32..+1.27%). Other tiers still contain the previously reported
positive intervals. No zero-regression claim.

Run 48008471832 completed successfully, including all six platform
check-and-test jobs and nightly fuzz. New isolated candidate
b753cc7dd101f85abbcc0535a47168230bb6a4ea retains concrete modern header
references for retrieval and rendering. 27 focused tests and strict
Clippy passed. Runs 48010300411 (paired) and 48010301068 (correctness)
were still running at capture. This latest candidate is not integrated.

The separate extended-row performance probe was not implemented:
the execution request was blocked by the environment. Do not treat
the ordinary opening fixtures as extended-row qualification.
