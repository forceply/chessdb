# Complete membership and official SCID comparative closure

Disposition: HOLD publication and independent final acceptance. Frozen shared source a5bde9e41d421e2302649bc95043bb60bfd3a5a3, proposed additive event SPI 0c993c1b63f74113b42f4362b8f23f91163e34bc. Do not claim SCID parity. All development on aiserver; all substantial builds and tests on hosted CI.

## Full ordered membership

Source 0eba0e7f1a9b39d9b16e1797db63df9839ba093d, run 49321186964; artifacts 16773442810 (25K) and 16772427868 (100K). Both jobs SUCCESS, 36 cells each, all complete ordered sequences identical across A/A2/B and across all four native profiles (PlyByte Compact/Reference, ScidVault uncertified/certified). Actual vectors retained in artifact; every ID compared, not just digest. First page, resumed page and sampled witness signatures within profile also equal. All six durable source files passed post-audit checksum. 100K counts all 100000, root 100000, e4 56464, Sicilian 2063, Boolean 81973, rated 80, material 43806, fragment 85748, mirrored persistence 306. 25K analogous counts in summary. Not a claim of all-witness or all-variation parity; scope nine mainline query shapes. Untimed audit, not an execution performance measurement. Do not infer one million complete ID parity from this run.

## Official SCID native API comparison

Corrected harness 01de069893862c65d1299cc87a010a957cf7947f, run 49320960054, artifacts 16773572809 (25K), 16774512375 (100K). Both SUCCESS, all 32 profile/workload cells admitted by exact count and first 25 ordered IDs. Identical SI5 payload for official and ScidVault; common normalized PGN input for PlyByte. All durable payload checks passed. Official SCID pin 4a0d935680980ef135db089d7292bac18f76b1ca. Same-runner randomized paired 15 blocks. Count plus first25 only, not statistics, witness, arbitrary ranked page, or continuation. Driver opens excluded; ScidVault certified preparation excluded and recorded separately in raw rows. Same result scope does NOT establish equivalent source-validation obligations. Official native public API adapter only; no comparator implementation inspection or Room 1 access.

100K medians (ms):
| Case | Official | Compact A | Compact B | Reference B | ScidVault B | Certified ScidVault B |
|---|---:|---:|---:|---:|---:|---:|
| All | 0.001868 | 19.256 | 19.885 | 20.642 | 2.308 | 2.363 |
| Root | 0.377452 | 61.044 | 59.204 | 57.893 | 388.006 | 1.061 |
| e4 | 4.312578 | 396.395 | 73.390 | 73.209 | 410.152 | 27.414 |
| Sicilian | 4.110896 | 778.446 | 87.594 | 87.749 | 396.818 | 25.628 |

Compact e4 ~5.40x and Sicilian ~8.89x faster than published dependency; still ~17x and ~21x slower than official count/page. Certified ScidVault ~6.4x and ~6.2x slower than official, excludes preparation. Root certified ~2.8x slower. All-game ratio dominated by microsecond official operation and per-row Rust execution; cannot attribute to board replay. Non-target adverse results: 100K ScidVault all +4.26% (CI 1.022–1.059), certified all +4.03% (CI 1.021–1.062), certified root +9.38% (CI 1.069–1.121), unprepared e4 +0.83% (CI 1.004–1.014); 25K certified root +6.61%, unprepared e4 +1.43%. Preserve controls and raw evidence; no blanket zero-regression assertion. No claim SCID superiority for workloads it did not execute. Previous failed logging harness retained.

## Decision and implementation: uniform membership without repeated header/replay work

PlyByte 144ceb4d46cb33a58144737b9460dc2b31a4d612 executes a general ReplayPlan and per-record header/facts path even for True and standard-root existence. Official scope exposes this as a distinct problem from replay. Native exact total already available from header table cardinality, and ID-ordered cursor already supported by shared PreparedPage.finish_ordered/SortKey.by_id. Need a driver-owned proof for eligible active universe, not assumptions about dense ID range, source start, or malformed records.

New disposable adapter source a0efc1656249ff9b7601521116568e2118af99d4 run 49325041654, 25K/100K. Extends prior verified-pin adapter (same prior adapter in all arms). Existing full verifier derives two booleans during its existing record loop: all game kind and all standard start. Reset before verify and set only after successful full verification and cancel check, within exact pinned transaction. For strict default Query(True) or the strict default standard-root mainline exists window 1..u16::MAX length1, only when proof establishes all matching, use native header cardinality and bounded ordered key cursor; no repeated header decoding or replay. Count-only skips cursor. Resume bound excludes prior ID without assuming contiguous IDs. Uses shared canonical cursor validation and finish_ordered; preserves total across suffix. Unverified, mixed eligibility, custom starts and all other query shapes retain existing path. Existing full verifier cost reported separately and included in pinned wall time, no claim cold acceleration or persistence. Timing 10 paired triples and first/resumed pages/count/page-only; unverified and verified parity. No source changes to real PlyByte repository. Must verify fixture admission and add mixed kind, deletion gap, custom start, stale cursor, cancellation, malformed payload and proof lifetime tests before considering production integration. This is a narrowly targeted native adapter research lane, not a shared mandatory execution strategy.

## Additive event SPI platform and native performance

Full qualification run 49320868184: eight jobs SUCCESS (Linux x86/ARM, Windows x86/ARM, macOS Intel, MSRV, documentation/archive, current pinned native downstream); macOS ARM cancelled before executing. Retry workflow source d8ade63b222beee629b6204e3e17609bc4607b52 run 49325176927, hosted macos-15, explicitly verifies arm64 and checks out exact 0c993c1 source, workspace checks, no owner machine. Pending.

Native non-use regression screen source 74a7e6f5cbcd038f6fb9677445f8bac421657084 run 49324364953. CBVault published 0.6.0 source, rich 100K verified CBH/2CBH. A/A2 same frozen a5bde9e, B additive event SPI exact source (only workflow differences). Existing driver never calls new methods. 24 cells, full ordered binary ID digest and sampled witnesses, count/page checks, independent arms and 10 paired blocks; all native query tests. Pending. No claim accepted yet.

Million native driver run 49314318117 job 151740038597 still in paired benchmark, 100K passed. Keep independently versioned raw evidence and exact source. No further production merge or release authorization. Final review must examine official gap and prioritize native candidate plan/cheap direct membership versus additional generic replay speculation. Agent 3 adaptive hot/cold postings and Agent 1 sequential native replay experiments remain separate, and should be compared on equal requested operations.
