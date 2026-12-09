# Coordinated API freeze candidate — not yet accepted

Target public API: ceba817d82c8b5b15bfef8b033f418e3141cc4a5.
The standalone six-platform and external archive consumer checks passed in 48135214241; downstream qualification at its old pins did not. The exact current native candidates are in ci/downstream-pins.json. Preserve static dispatch, optional execution, explicit coverage and typed visitor errors. No releases are authorized by this checkpoint.

## Performance gate

- CBVault: aa00eda, based on fbb9fdd without the unqualified scope-transfer optimization. Hosted run 48159448206. The preceding original-baseline and paired flags remain open.
- PlyByte: c15424c, with canonical rating/count migration and separated read profiles; excludes unqualified dictionary memo. Hosted run 48159772830. The compact native rating codec preserves common scalar bytes; exceptional tags and prior extended rows require format and round-trip qualification.
- ScidVault: native preintegration checkpoint 7fddfa3f5f80b352dd4bec0cade137cabcdef941 still uses an earlier ChessDB pin; not final integration evidence. Coordinate with the active ScidVault agent, do not overwrite its branch.
- Native ID width: PlyByte 6cdb099, hosted run 48142468785 (12/12 jobs, 24 measurement series). 32-bit LMDB keys reduced synthetic B-tree size by 6.2–6.4%; median sequential scan and random lookup were 2.26% and 3.69% slower. Retain u64 logical IDs. This is a synthetic attribution screen, not a production format comparison.

## Ecosystem proposals

CBVault 086a003: Hydra64-inspired independent reader parity and RookStudio-inspired positioned archive access. Audit actual correctness gaps independently; archive experiment is not an API-freeze blocker. No nonpermissive code reuse.

PlyByte e28451c: OpenChessDB/Brett/Ruru position-index incumbent comparisons; retain exact semantic gates, native LMDB baseline, licensing and corpus constraints. 3fac4fb: independent Brett structural pruning. Both are isolated research until measured, not requirements to redesign the public API.

ScidVault share-native-performance-findings 566e4a0: compact scope, demand-directed decoding, bounded preparation, adaptive traversal and sparse facts. Transfer only qualified optimizations. Current scope and dictionary experiments are preserved with negative evidence rather than accepted.

No gate relaxation, no release claim, no publication. Independent reviewer handoff requires successful coordinated correctness and performance evidence against the incumbent baselines.

## Remaining qualification (2026-12-08)

- Coordinated native integration passed on the preceding pin; the PlyByte CLI migration is now included in the updated pin. Requalify the full workspace.
- Independently test exceptional rating facts in indexed opening queries: positive narrow Elo posting selection must not suppress canonical Unsupported or Undecodable errors. Qualify any required fallback or exception-posting representation for both semantics and performance.
- Qualify persisted extended-record legacy wire migration explicitly before publication.
- CBVault benchmark flags remain open; no performance gate waiver. ScidVault still requires final contract adoption.


## 2026-12-08 further qualification checkpoint — NOT accepted

The original coordinated contract/correctness workflows at the preceding pins passed:
ChessDB [contract](https://github.com/itshak/chessdb/actions/runs/48160807231),
[remediation](https://github.com/itshak/chessdb/actions/runs/48160807248),
PlyByte [correctness](https://github.com/forceply/plybyte/actions/runs/48160753915).
Do not interpret these as qualification of subsequent commits.

### Current engineering candidates (not coordinated release pins)

- CBVault \`94ad53cf2d284140c4ba935d51ac41396695488d\`: validated mapped-frame read, authored multilingual/raw annotation parity tests, keyed mainline specialization experiment. Prior candidate \`05011b0\` passed six-platform correctness, MSRV, alternate chesscore, fuzz and standalone naming but failed paired performance.
- PlyByte \`b1ef63eb78dfeb0b5483192708676c810f426469\`: historical extended metadata reader, transactional narrow-rating certificate, separated scalar/rich decoding, filtered mainline posting decoder and common legacy decoder separation. These are not accepted until the new gates complete.
- ChessDB public API remains \`ceba817d82c8b5b15bfef8b033f418e3141cc4a5\`. ScidVault's active integration is not overwritten; final pin coordination remains open.

### Hosted measurements and decisions

- [PlyByte original-baseline opening qualification](https://github.com/forceply/plybyte/actions/runs/48164460187): all four jobs completed with performance flags. 100k root rows improved 13.4–15.8%, e4 rows improved 7.8–7.9%, but combined-Elo rows regressed 2.7–4.4%. Some 25k measurements were unstable and/or regressed. No flags waived.
- [Filtered first-mainline decoder, normalized executable path](https://github.com/forceply/plybyte/actions/runs/48168231785): first 25k seed 730840 job had zero flags against the original baseline; combined-Elo rows/count/next improved about 40% against both baselines. Root next still flagged against the previous candidate. Other jobs incomplete at checkpoint. The initial test compilation failed on inferred collection type; fixed in \`5ac9a20\`. New correctness: [48169270369](https://github.com/forceply/plybyte/actions/runs/48169270369). This is not a claim of full parity or qualification at the newest head.
- [Supplemental codec](https://github.com/forceply/plybyte/actions/runs/48166627868): 5k/25k scalar and rich jobs passed after separating scalar initialization; bare retrieval flagged at both sizes (median +2.9%/+1.4%). New common-row separation candidate: [48169271757](https://github.com/forceply/plybyte/actions/runs/48169271757). 100k preceding results were incomplete.
- [CBVault original-baseline qualification](https://github.com/itshak/cbvault/actions/runs/48164884360): exhaustive move oracle passed six platforms; native/replay flags remain. [Normalized diagnostic](https://github.com/itshak/cbvault/actions/runs/48164884386) completed; diagnostic completion does not certify no regression.
- [CBVault isolated retrieval ablations](https://github.com/itshak/cbvault/actions/runs/48167269221): both smoke jobs completed. Removing mainline specialization slows random retrieval. Retain it; do not infer equivalence from overlapping intervals. Standard jobs incomplete.
- [CBVault current paired qualification](https://github.com/itshak/cbvault/actions/runs/48168791344) has smoke and standard failures; [original-baseline rerun](https://github.com/itshak/cbvault/actions/runs/48168789007) incomplete. Keyed streaming experiment not accepted.
- [Independent Brett-inspired 56-byte structural screen](https://github.com/forceply/plybyte/actions/runs/48166177061): all four 25k/100k two-seed jobs passed correctness (72 query/corpus/seed configurations). Supported narrow patterns benefit; queen/any-piece workloads lose pruning and become much slower. Preserve experiment only, not general replacement. See \`forceply/plybyte@0cd2615\` OpenSpec experiment record. No real-corpus or mutation qualification claimed.
- Hydra64-inspired raw multilingual annotation fixtures are independently authored, with no competitor code or ambiguous encoding guessing. Positioned archive access, other external index approaches, and final ScidVault integration remain open.

All testing/compilation/benchmark execution was hosted. No release, threshold relaxation, publication, independent reviewer handoff or contributor-facing final API freeze. Do not advance coordinated dependency pins on the strength of diagnostic or partial results.


## 2026-12-08 integration and attribution checkpoint — NOT accepted

- ScidVault isolated branch experiment/chessdb-final-contract-adoption adopts exact ChessDB and chessdb-exec ceba817. Candidate 621f050 passed [strict correctness and lint](https://github.com/forceply/scidvault/actions/runs/48176893600), 60 tests passed, two ignored; [metadata](https://github.com/forceply/scidvault/actions/runs/48176564193), [writer faults](https://github.com/forceply/scidvault/actions/runs/48176564133), [parser fuzz](https://github.com/forceply/scidvault/actions/runs/48176564132) passed. Typed visitors, sparse rating coverage and standalone qualification crates migrated. Prior native physical runtime failed to compile the old header page benchmark; 621f050 fixed that conversion. aaa74bc rejects unrepresentable SI4 award facts and adds rating-bound tests; [new correctness](https://github.com/forceply/scidvault/actions/runs/48177791546) and [six-platform codec runtime](https://github.com/forceply/scidvault/actions/runs/48177792031) pending. Latest 4e22797dc0e8b51c0677b3896fa6656e56904dbc changes comparison baseline to exact 7fddfa3 preintegration revision, retaining matched workload (only trait import differs, equality checked). [Query comparisons](https://github.com/forceply/scidvault/actions/runs/48177941656) and [paired writer](https://github.com/forceply/scidvault/actions/runs/48177941609) queued. Active v0.2 work not touched.
- PlyByte 1bd6c2a12619059a4ae1cbe0fb1a36d196827824: [correctness](https://github.com/forceply/plybyte/actions/runs/48173118314) 13/13, [codec](https://github.com/forceply/plybyte/actions/runs/48173146646) 8/9. Remaining 100k bare retrieval B/A 1.01021, CI [1.00753,1.01326]. [Opening](https://github.com/forceply/plybyte/actions/runs/48173152644): both 100k seeds clear, both 25k seeds flagged (OR/NOT/e4 against original and root next against preceding candidate). No flags waived.
- PlyByte isolated common-opening-prefix f9b08e9: checked common compact prefix with serde fallback and differential malformed/truncation tests; initial Clippy failure only, caff9a4 fixes type alias and test placement. [Correctness](https://github.com/forceply/plybyte/actions/runs/48177640199) queued; [opening benchmark](https://github.com/forceply/plybyte/actions/runs/48176856785) at f9b08e9 one 25k job passed, one flagged, 100k incomplete; not accepted. Isolated supplemental projection 5fc0174 implements event date, award method and non-Elo rating demands on query paths, including annotation view; [correctness](https://github.com/forceply/plybyte/actions/runs/48177221645) and [codec](https://github.com/forceply/plybyte/actions/runs/48177220651) incomplete.
- CBVault a8b64fd: consolidated correctness passed; six of eight paired performance jobs flagged. Linear PGN emission experiment 50403e9af0374fa5db03f1a74e2dc5c5c685f283: branch-free contiguous SAN traversal and parity tests, preserves variation traversal. [Consolidated qualification](https://github.com/itshak/cbvault/actions/runs/48176355124) correctness/MSRV all passed; five paired jobs flagged, two passed, one pending at checkpoint. [Original-baseline qualification](https://github.com/itshak/cbvault/actions/runs/48176361952) incomplete. Experiment not accepted.

No release pin advanced. All test/compile/benchmark execution remains hosted. The initial API migration and prefix lint failures were corrected on separate commits; only completed runs at their exact revision are evidence. No publication or final API freeze.


## 2026-12-09 coordinated three-driver qualification and unresolved performance gates

- ChessDB 8d0282231c566a5fb577a12f6aecf311bc86a40a: [qualification](https://github.com/itshak/chessdb/actions/runs/48179633119) succeeded, nine jobs, publication skipped. The native integration job now checks actual private ScidVault 4e22797 alongside existing CBVault aa00eda and PlyByte 77e9be3 pins; disposable dependency manifests use the exact common checkout and assert a unique ChessDB and registry GigaChess identity. This is correctness of these pins, not performance or public ScidVault acceptance.
- ScidVault aaa74bc [correctness](https://github.com/forceply/scidvault/actions/runs/48177791546): 61 passed, two ignored, strict lint. [Native runtime](https://github.com/forceply/scidvault/actions/runs/48177792031) six of six. Independent reader/writer at 621f050 [passed](https://github.com/forceply/scidvault/actions/runs/48176564358). At 4e22797 [paired writer](https://github.com/forceply/scidvault/actions/runs/48177941609) exact physical output parity; bootstrap of 30 paired ratios (5,000 resamples) gives rich copy ratio 0.98018 CI [0.97656,0.98707], plain copy 1.01092 CI [1.00861,1.01254]. The old workflow's success was parity/measurement, not a no-regression verdict. [Comparative](https://github.com/forceply/scidvault/actions/runs/48177941656) quick independent passed, full with Brett pending.
- ScidVault isolated sparse rating template experiment e516442 [correctness](https://github.com/forceply/scidvault/actions/runs/48179946751) 62 tests passed, two ignored, exhaustive 65,536 native rating-word parity across supplemental kinds. No physical change. f4a9d8d adds strict paired writer gate with A/A controls, positive CI flags and inconclusive classification, invoked after both corpus measurements. [Gated rerun](https://github.com/forceply/scidvault/actions/runs/48180646870) queued. Not merged into integration or v5 branches.
- PlyByte common prefix f9b08e9 [opening](https://github.com/forceply/plybyte/actions/runs/48176856785) 3/4 cleared; one 25k OR counted B/A 1.17479 CI [1.02186,1.25174], B/previous 0.89018 CI [0.87629,0.96823]. [Codec](https://github.com/forceply/plybyte/actions/runs/48176861366) 8/9; only 5k bare retrieve ratio 1.00845 CI [1.00002,1.01276]. Lint-corrected caff9a4 [correctness](https://github.com/forceply/plybyte/actions/runs/48177640199) 13/13. Isolated 68d2356 opening empty-facts experiment avoids per-row lookups only when the same read transaction proves the facts table empty, with mutation scope parity tests; [correctness](https://github.com/forceply/plybyte/actions/runs/48180464743), [opening paired](https://github.com/forceply/plybyte/actions/runs/48180463937) pending. No persisted marker added.
- PlyByte supplemental 5fc0174 [correctness](https://github.com/forceply/plybyte/actions/runs/48177221645) 13/13 and [codec](https://github.com/forceply/plybyte/actions/runs/48177220651) 9/9. 389f50d completes borrowed header fact coverage against owned record while borrowing mapped dictionary strings and scalar prefix; supplemental attributes still use checked private decoding. [Correctness](https://github.com/forceply/plybyte/actions/runs/48179575490) 13/13, exact-head [codec](https://github.com/forceply/plybyte/actions/runs/48180854198) and [opening](https://github.com/forceply/plybyte/actions/runs/48180859709) queued. Do not conflate preceding codec evidence with new head.
- CBVault linear emission 50403e9 failed six of eight paired jobs, including repeated rich PGN flags; not accepted. Isolated sparse PGN note dispatch 5c3fd83 avoids empty note ranges and preserves annotations beyond final ply. [Consolidated](https://github.com/itshak/cbvault/actions/runs/48180192751) initial five jobs: two pass, three fail. Rich and smoke seed 19471 cleared PGN flags but classic random moves remains flagged in both, modern random moves in smoke. [Original baseline](https://github.com/itshak/cbvault/actions/runs/48180197184) pending. No blanket regression waiver; random-move flags cannot be explained by PGN dispatch alone.

All compile/test/benchmark execution is on hosted CI. Active development branches were preserved; qualification pins are not release authorization. No publication, no acceptance claim, no threshold relaxation. The existing ecosystem proposals remain tracked; no new relevant proposal commits beyond the recorded evidence at this check.


## 2026-12-09 consolidated candidate checkpoint — NOT accepted

- ScidVault e516442 passed six-platform native runtime (48179946685), independent conformance (48179946728), historical SCID3 conformance (48179946538), and strict correctness (48179946751). Strict writer qualification at f4a9d8d [48180646870](https://github.com/forceply/scidvault/actions/runs/48180646870) passed with zero positive regression flags and exact physical output parity. Plain copy B/A 1.000877, CI [0.995566,1.008546] (inconclusive); rich copy 0.989677, CI [0.983335,0.999881]; plain RSS 0.990670, CI [0.986599,0.996319]. Other inconclusive cells are not equivalence claims. The old full comparative job 48177941656 failed due to malformed Python in the harness comparison, corrected in b414d6c. Dedicated 100k paired session [48185303931](https://github.com/forceply/scidvault/actions/runs/48185303931) at 313035c passed identical workload and output fingerprints; 30 randomized A/A2/B samples. Exact count ratio 0.982765 CI [0.981228,0.985829], opening count 0.992719 CI [0.991833,0.993882], statistics 0.992426 CI [0.990831,0.995029]. First page, metadata count, exact first page inconclusive; zero positive flags. Script-only 99cd692520185a1ce1a5331f018b6c6286bbe8bb automates the same strict CI classification; [session](https://github.com/forceply/scidvault/actions/runs/48186291040) and [comparative](https://github.com/forceply/scidvault/actions/runs/48186291177) running. No changes to active v0.2 development.
- PlyByte 68d2356 [opening](https://github.com/forceply/plybyte/actions/runs/48180463937) passed all four jobs against both baselines and [correctness](https://github.com/forceply/plybyte/actions/runs/48180464743) passed 13/13. 100k OR counted ratios 0.81008 and 0.80791 against original; 25k intervals overlap unity. Supplemental 5fc0174 passed 13/13 correctness and 9/9 codec; 389f50d passed 13/13 correctness but standalone opening flags remained. Combined branch experiment/combined-contract-qualification cherry-picked both supplemental commits onto the empty-facts optimization, resolving only the compact-record insertion conflict. 3fed91abe3b9d5342ef7ca7bd99e0f4158df0260 also fixes empty stored text to canonical Missing in borrowed, shared and selected-name views; fixture checks parity and negation. Exact-head [correctness](https://github.com/forceply/plybyte/actions/runs/48186612526), [opening](https://github.com/forceply/plybyte/actions/runs/48186647530), [codec](https://github.com/forceply/plybyte/actions/runs/48186643048) not complete. Intermediate 9f59471 opening passed both 25k jobs at checkpoint, 100k incomplete. Do not transfer standalone benchmark verdicts to combined head.
- CBVault sparse note dispatch 5c3fd83 [paired](https://github.com/itshak/cbvault/actions/runs/48180192751) cleared all 16 annotated PGN measurement cells (approximately 18–33% faster); remaining random-moves and broad flags mean 3/8 paired jobs passed in full. 1e04c1d removes unqualified keyed specialization, retains MainlineOnly, and appends valid classic UTF-8 names directly with original fallback for other encodings; exhaustive two-byte and longer/truncation differential tests. da711a2 changes modern lookahead to raw words with unchanged branch marker semantics; [paired](https://github.com/itshak/cbvault/actions/runs/48185935300) and [original](https://github.com/itshak/cbvault/actions/runs/48185939713) have remaining flags. In particular modern random-moves smoke/standard, and variable classic/modern stream allocation counts are not waived.
- CBVault experiment/bounded-classic-reorder 6ac7e21 fixes classic parallel admission: previously in-flight count was released before arena return, permitting extra allocation. Fixed ring/free-list, mutex-guarded cancellation, worker/consumer unwind notification, and slow-consumer/panic recovery tests; [paired](https://github.com/itshak/cbvault/actions/runs/48187038138), [original](https://github.com/itshak/cbvault/actions/runs/48187042077) incomplete. Latest 33b20633056e9450d4a8175809c59287e1771393 uses direct encoded role/color bitboard checks in modern move validation; retains normal transition legality checks and original diagnostic text via error-only piece lookup. Test-only prior implementation is an exhaustive differential oracle over all words at five positions. [Paired](https://github.com/itshak/cbvault/actions/runs/48187576256), [original](https://github.com/itshak/cbvault/actions/runs/48187580979) incomplete. No claim that this resolves remaining flags until full measurement.
- ChessDB unchanged public API and existing coordinated pins: [contract](https://github.com/itshak/chessdb/actions/runs/48181025383), [remediation](https://github.com/itshak/chessdb/actions/runs/48181025497) passed at 8e5cc2a. Do not interpret old-pin correctness as latest-head integration. Final pins and independent review remain blocked by exact-head correctness/performance completion.

All implementation is isolated; compilation, tests and benchmarks remain exclusively GitHub-hosted. No gate thresholds relaxed, no publication or release approval.

## 2026-12-09 latest exact-head downstream correctness candidate

This isolated coordination branch advances **test pins only**, not any publication
authorization. The public ChessDB API remains ceba817. CBVault stays at the prior
correctness-qualified aa00eda until the focused remediation is complete.

- PlyByte 3fed91abe3b9d5342ef7ca7bd99e0f4158df0260 has cleared all 26 jobs:
  [correctness 13/13](https://github.com/forceply/plybyte/actions/runs/48186612526),
  [opening 4/4](https://github.com/forceply/plybyte/actions/runs/48186647530),
  [codec 9/9](https://github.com/forceply/plybyte/actions/runs/48186643048).
  This is the exact combined supplemental/borrowed-header/empty-facts/text-fact
  revision. Do not rework or advance it without a specific substantive defect.
- ScidVault 99cd692520185a1ce1a5331f018b6c6286bbe8bb has passed
  [strict automated paired session qualification](https://github.com/forceply/scidvault/actions/runs/48186291040).
  Its preceding runtime/writer evidence remains documented above. Full independent
  comparative workflow 48186291177 remains incomplete at this check; do not
  equate this downstream test pin with full release acceptance.
- CBVault 33b2063 [consolidated run](https://github.com/itshak/cbvault/actions/runs/48187576256):
  correctness/MSRV/fuzz all green, six of eight paired jobs fail **only** modern
  random-moves. B/A medians +0.80% to +4.56%, positive intervals. Direct bitboard
  experiment not selected. 6ac7e21 retained the bounded classic arena correction
  and has a narrower native regression profile. New isolated
  experiment/checked-frame-qualification 487195c validates the mapped modern
  prefix once with the same checksum, length checks and diagnostic fallback;
  truncation and single-byte mutation differential coverage. 3aba020 adds a
  fixed-slot modern reorder ring and reused positioned annotation scratch,
  with both-mode slow-consumer and panic-recovery tests. Both are experimental.
  No random-moves flags, classic position replay flags or modern allocation flags
  are waived. Hosted targeted decoder attribution 48191766060 and full exact-head
  qualification remain pending.

Independent reviewer is now investigating architecture and methodology separately.
All testing/compilation/benchmark execution remains hosted. No release authorized.


### Follow-up qualification and unresolved flags

- [Updated three-driver downstream receipt](https://github.com/itshak/chessdb/actions/runs/48192004977) passed at 79e47199dd9f87e06c21444fb7e9df77cfa89e9e. Downloaded receipt confirms exact pins CBVault aa00eda, PlyByte 3fed91a, ScidVault 99cd692 and identical ChessDB/registry GigaChess identities in all four workspace resolution checks. Other jobs incomplete at checkpoint.
- Exact-head PlyByte opening artifacts report zero original and preceding-candidate flags in all four jobs. At 100k, root row median B/A ratios 0.7332 and 0.7101, e4 rows 0.8080 and 0.7922, counted OR 0.8094 and 0.8023. Do not interpret zero flags as mathematical proof of equivalence in every cell.
- ScidVault [standalone strict session](https://github.com/forceply/scidvault/actions/runs/48186291040) passed, with three significant improvements and three inconclusive cells. However [full comparative](https://github.com/forceply/scidvault/actions/runs/48186291177) FAILED the strict paired 100k gate at the same 99cd692 revision: opening count B/A 1.006805 CI [1.000777,1.014609]; opening statistics 1.006435 CI [1.002137,1.010259]. Same physical source hashes and exact output fingerprint. Do not select the successful environment and ignore the failure. Isolated ScidVault experiment/opening-count-qualification bbbb468a25a26297826b67c267bd3cca0c914546 reuses full validated native exact membership for count-only, preserves opening-specific corruption diagnostics, removes redundant per-event cancellation dispatch (scanner retains 64-byte polling and entry/exit checks); tests membership vs continuation, corrupt suffix and cancellation. [Correctness](https://github.com/forceply/scidvault/actions/runs/48193182337), [paired session](https://github.com/forceply/scidvault/actions/runs/48193182447), [full comparative](https://github.com/forceply/scidvault/actions/runs/48193182281) pending. Current coordinated test pin remains 99cd692.
- CBVault mapped-prefix 487195c still has multiple positive random-moves flags in its partial consolidated evidence [48191757419](https://github.com/itshak/cbvault/actions/runs/48191757419). The ring change 3aba020 is separately queued in [48191907800](https://github.com/itshak/cbvault/actions/runs/48191907800); no qualified claim. New diagnostic-only a2325e61a7df78bbf23b5fd35692e6f0713dc6e7 [stage attribution](https://github.com/itshak/cbvault/actions/runs/48192444781) isolates header, frame, replay, entity, decode and end-to-end costs using exact workload fingerprints, randomized A/A2/R/P/B, independently rebuilt baseline R, normalized executable path and CPU affinity on 100k/scale fixtures. Stage results cannot substitute for complete acceptance. The previous direct bitboard optimization failed and remains excluded.

No implementation branches or reviewer worktrees modified. No publication or API approval. No threshold changes.


## Independent review remediation checkpoint — 2026-12-09

Reviewer report: independent worktree branch review/independent-qualification-20261209
at c76fe92 (additional uncommitted reviewer reports were inspected read-only).
Do not edit or appropriate that worktree. Findings F01–F10 in its README are the
basis of the following implementation track; this is not independent approval.

- F01 annotation inventories: aa3fcda implements authoritative predicate-specific
  inventory preflight, permits explicit non-default supported inventories, preserves
  unqualified behavior and validates every Boolean leaf. d187430 adds mixed leaves.
  Test wildcard correction in 77da900 handles non-exhaustive inventories. Initial
  CI failed solely on missing wildcard in the new external fixture. Current
  [contract](https://github.com/itshak/chessdb/actions/runs/48195488043) has
  six successful jobs at checkpoint including the real three-driver integration.
- F03 typed variations and F04 private lanes: common public source d187430fb6435d824a8e19e820b3ea50ab550042.
  BorrowedVariations now returns VisitError<Driver,Visitor>. CBVault 2726513 carries
  typed failures through the replay sink instead of synthetic corruption. PlyByte
  a7878ab5595eb4d6809e6e67e68add6bed5aed88 carries both types through the borrowed
  column traversal and owns the identical formerly shared lane primitive privately.
  Independent fixture and actual native driver visitor prefix/error tests added.
  [PlyByte correctness](https://github.com/forceply/plybyte/actions/runs/48194844338)
  12/13 complete successfully, [opening](https://github.com/forceply/plybyte/actions/runs/48195437487)
  and [expanded codec](https://github.com/forceply/plybyte/actions/runs/48195432781)
  pending. The public API is **not frozen**.
- F02 registry feature boundary: previous unpublished optional-Rayon commit
  7b7af54 is staged as GigaChess 0.4.2 at da6d5cbbdb7ca3e44fb498ba7bad3c4b4377b2a1.
  [Prepublication](https://github.com/itshak/gigachess-rs/actions/runs/48194993623)
  package job passed with actual independently reproduced archive and external
  consumer normal dependency trees: serial uses only arrayvec; default retains
  Rayon and Crossbeam. Five of six platform jobs had passed at checkpoint.
  Not yet published; ChessDB still uses registry-compatible 0.4.1 in native
  qualification. Final public archive requires actual 0.4.2-or-later identity
  and a fresh contract-only dependency tree, not a hidden source patch.
- F06 historical gate: f234d6ce23e35a853e748326a98f0f2dd235d487 independently
  gates both B and B-old, keeps A/A drift and inconclusive flags, adds second seed.
  [18/18 jobs passed](https://github.com/forceply/plybyte/actions/runs/48194372169).
  Original 100k bare historical retrieve 1.005705 CI [1.000567,1.009548]
  is retained. Fresh runner seeds 668291 and 96401 yielded 0.994280
  CI [0.988270,1.004511] and 0.991884 CI [0.986430,1.002365].
  Neither proves equivalence or improvement, but original positive flag did not
  reproduce. Both source file hashes unchanged. Corrected common-adoption
  candidate a7878ab must independently pass same expanded gate.
- F09 CBVault compact chunk scheduling dabeae6 derives bounded ordinal ranges
  without allocating per source record; verifies exhaustive small schedules,
  last partial batch and maximum u32 ID. Tests in both actual native variants
  verify typed visitor failures. Initial strict Clippy failed for test-module
  placement; 5df54f0cf95d23ce8939e96cdf573eef022a961d moves tests to module end only.
  [Consolidated qualification](https://github.com/itshak/cbvault/actions/runs/48195788718)
  pending. Common 77da900 downstream pin dabeae6 has identical production code
  but does not certify successor's full tests.
- F05 CBVault [stage attribution](https://github.com/itshak/cbvault/actions/runs/48192444781)
  passed fingerprints: standard replay P/A 1.04668, B/A 1.05588; scale P/A
  1.05314, B/A 1.05377. Frame B/P 1.03042 standard, 1.02126 scale. Names
  B/P 0.96691 and 0.96762. Full retrieval B/A 1.04574 and 1.04064.
  56f1c9a4b260a9e896217ccf42a64747b92a30ef
  [isolated ablations](https://github.com/itshak/cbvault/actions/runs/48196115454)
  builds A/A2/R/P plus B (restore token lookahead), C (restore modern Line),
  D (both), F (restore pre-prefix framing). Exact input signatures, normalized
  executable path, CPU pinning, patches and binaries retained. Diagnostic not
  release approval. Keep independently successful PGN and resource corrections.
- F10 ScidVault bbbb468 standalone [48193182447](https://github.com/forceply/scidvault/actions/runs/48193182447)
  zero flags, opening count -8.78%, statistics -10.38%, first page -3.23%.
  6980fe42a713bb75499b2ace829f5bf204670c00 adopts corrected common source,
  requires four randomized hosted seeds, explicit actual Intel/AMD coverage
  and zero flags in all receipts. [CPU qualification](https://github.com/forceply/scidvault/actions/runs/48195081807)
  first two receipts: Intel Xeon 6975P-C exact count +0.402% CI [1.001556,1.006859];
  AMD EPYC 7763 exact count +1.001% CI [1.005704,1.015244]; opening count and
  statistics both improve strongly on both. Flags are not waived.
  3109ab45a8feb8ed54b06aadc8bf81fb5d325f90 selects existing validated exact plan
  once per query rather than allocating generic executor and dispatching on every
  record; preserves full validation, deleted filtering, certified prefix and
  reference parity. [Correctness](https://github.com/forceply/scidvault/actions/runs/48196436489),
  [CPU matrix](https://github.com/forceply/scidvault/actions/runs/48196436475),
  [comparative](https://github.com/forceply/scidvault/actions/runs/48196436368) pending.
- F07/F08 packaging/versioning remain release blockers. README corrects rating
  example and distinguishes unreleased API from published 0.2.0. New proposal
  qualify-versioned-release-archives requires breaking 0.3.0 package family
  and actual archive registry receipts before publication. Version changes
  deferred until source/performance qualification and owner acceptance of
  package scope. No premature tag, merge or registry upload.

All source changes isolated, reviewer worktrees untouched, all build/test/bench
execution GitHub hosted. No relaxation or publication. The coordination
checkpoint records completed evidence separately from queued or failed gates.


## 2026-12-09 morning remediation evidence

Exact completed runs:
- ChessDB 77da900 [48195488043](https://github.com/itshak/chessdb/actions/runs/48195488043): 9/9 including real three-driver integration; publication skipped. Public source d187430 and test/receipt successors passed.
- GigaChess 0.4.2 da6d5cbb [48194993623](https://github.com/itshak/gigachess-rs/actions/runs/48194993623): 7/7 six platforms and package. Reproduced exact archive SHA256 86ddacfce2f9699c2237ba44d2722c5b36b992440e31315339cfc37fc8b4d375.
- ScidVault 3109ab45a8feb8ed54b06aadc8bf81fb5d325f90
  [correctness](https://github.com/forceply/scidvault/actions/runs/48196436489),
  [CPU matrix 5/5](https://github.com/forceply/scidvault/actions/runs/48196436475),
  [full comparison 2/2](https://github.com/forceply/scidvault/actions/runs/48196436368).
  All four CPU-specific receipts show no positive flags and no A/A drift flags.
  Exact count B/A 0.981933 Intel 8573C, 0.985098 Intel 6975P-C,
  0.981738 AMD 7763, 0.991272 AMD 9V74. The last interval crosses parity
  [0.988321,1.000858]; do not claim universal speedup. Opening count
  8.38–9.25% faster; statistics 7.66–9.74% faster across the four hosts,
  all positive improvements supported by intervals. Retain exact source as
  selected performance-qualified private SI4 integration; no public SCID
  opener or publication approved.
- PlyByte a7878ab correctness [13/13](https://github.com/forceply/plybyte/actions/runs/48194844338),
  opening [4/4](https://github.com/forceply/plybyte/actions/runs/48195437487),
  codec [17/18](https://github.com/forceply/plybyte/actions/runs/48195432781).
  5k bare retrieve flagged fresh-file 1.022182 CI [1.015781,1.037549],
  historical 1.024249 CI [1.018562,1.029964]; A/A 0.993746 CI
  [0.987887,0.998225], also drifted. Retain flags. New 1f92e6f
  fully checks common owned header tail, exact empty-tag map and frame
  termination; unusual ratings/IDs/metadata/malformed bytes use existing
  serde path. Exhaustive single-byte differential and truncation tests.
  [Correctness 13/13](https://github.com/forceply/plybyte/actions/runs/48235089830),
  [codec](https://github.com/forceply/plybyte/actions/runs/48235089739),
  [opening](https://github.com/forceply/plybyte/actions/runs/48235093555).
  Not yet selected; both performance matrices must pass.
- CBVault 5df54f0 [16/18](https://github.com/itshak/cbvault/actions/runs/48195788718),
  original baseline dabeae6 [48195262853](https://github.com/itshak/cbvault/actions/runs/48195262853)
  still flagged broad classic and replay. Matched ablation [48196115454](https://github.com/itshak/cbvault/actions/runs/48196115454)
  shows arm C (restore modern ordinary Line) replay ratios 1.00159 standard,
  0.99337 scale, vs incumbent 1.05084 and 1.04123. Full retrieval C/A
  0.99796, 0.99618; both intervals cross parity. Restore ordinary modern
  sink only in f172827 while retaining classic specialization and the raw
  lookahead. [48235003170](https://github.com/itshak/cbvault/actions/runs/48235003170)
  15/18, remaining classic random-moves smoke, classic header count
  standard, classic broad and modern random-moves scale. Scale modern
  interval [1.000188,1.011690] remains adverse. Original baseline
  [48235007011](https://github.com/itshak/cbvault/actions/runs/48235007011)
  still incomplete and contains flags. Candidate 9c858ba selects classic
  header generation once for entity lookup and scans the validated mapped
  count extent without range allocation; preserves positioned fallback.
  [Consolidated](https://github.com/itshak/cbvault/actions/runs/48236032774),
  [original baseline](https://github.com/itshak/cbvault/actions/runs/48236036633)
  pending. No gate waived.
- F02/F07/F08 actual common archives: isolated experiment/staged-versioned-030
  stages ChessDB/core, exec and conformance 0.3.0, removes the Git patch,
  requires GigaChess 0.4.2. dc362f20a571e5dc21759b00bc4a9a7d840eff92
  [48235917462](https://github.com/itshak/chessdb/actions/runs/48235917462) PASS.
  GigaChess exact previously verified archive reproduced. Actual three
  normalized .crate archives (not synthetic packages) installed via
  ephemeral loopback sparse registry, fresh Cargo home, literal README
  example and independent conformance driver. External core graph has
  only gigachess/arrayvec and unicode-normalization/tinyvec; no Rayon,
  Crossbeam or optional ChessDB packages. Consumer lock checksum proves
  all four registry identities and actual archives. Source workspace
  all/no-default tests passed. Archive hashes at dc362f2: core
  87b00b2aa966672decb5d9233ca9937efe6f992d8b8750fd56fa95ebb538e987;
  exec 5d8dd6e48300fb8bd2291c4e63103d2ba6e8642411225ebac964b89481cde984;
  conformance ca1145b6d10d1cc86163c56ad5101d50365a1af0210a6f8df899a8a057081ab8.
  Successor c0917d4 [48236329213](https://github.com/itshak/chessdb/actions/runs/48236329213)
  extends to actual archive tests across six platforms and Rust 1.88,
  verifying same-run archive hashes before execution. Pending.
  The prior staging failures were workflow workspace nesting, existing
  evidence directory and literal README fence extraction; all corrected.
  Staged package logs warn that locked serde 1.0.229 family is yanked;
  inspect/select non-yanked versions and requalify before release rather
  than silently alter the dependency baseline. No registry publication.

Native package staging remains separate, awaiting exact accepted CBVault/PlyByte
source pins and versioned dependency graph. Proposed release family: GigaChess
0.4.2, common 0.3.0, PlyByte 0.3.0 (existing planned version), CBVault next
breaking minor to be confirmed by owner; ScidVault stays private until public
scope is explicitly approved and qualified. All builds/tests/benchmarks
executed in GitHub CI, not on aiserver. Reviewer branch untouched.


### Exact revised downstream qualification pins

PlyByte 1f92e6f completed all 35 jobs: [correctness 13/13](https://github.com/forceply/plybyte/actions/runs/48235089830),
[opening 4/4](https://github.com/forceply/plybyte/actions/runs/48235093555),
[codec 18/18](https://github.com/forceply/plybyte/actions/runs/48235089739).
The historical-file arms remain strict gates. This exact revision is selected
for renewed coordinated correctness qualification. ScidVault 3109ab4 is
selected from the CPU matrix and comparative evidence above. CBVault 5df54f0
remains a **correctness-only test pin**; its performance flags are unresolved.
The latest 9c858ba classic projection branch has additional flags; do not
adopt based on source correctness alone. [Classic ablation 48236900746](https://github.com/itshak/cbvault/actions/runs/48236900746)
compares exact baseline A and independent rebuild R, P f172827, B 9c858ba,
C restore ordinary classic replay, D restore old classic frame access,
F restore old name decoder. It uses identical random IDs, exact output
fingerprints and archived diffs across smoke and rich fixtures.

New test pins are not a release bill of materials. Registry/versioned
common-archive qualification remains separate and actual native package
qualification must use the final selected sources and common 0.3.0.


## Independent final architecture decision and F11 follow-up (2026-12-09)

Independent report 5dbbce709056b90360e3ac7752ed48f5e3f27f44 approves shared
contract architecture with optional native execution helpers; holds freeze
and publication. This implementation track adopts that distinction.
[Review](https://github.com/itshak/chessdb/blob/5dbbce709056b90360e3ac7752ed48f5e3f27f44/reviews/independent-qualification/README.md).
The prior coordinated source [48237047934](https://github.com/itshak/chessdb/actions/runs/48237047934)
passed nine jobs (publication skipped). Actual foundation archive workflow
[48236329213](https://github.com/itshak/chessdb/actions/runs/48236329213)
completed all eight jobs including the six OS/architecture targets and MSRV.
These qualify their exact prior revisions, not new driver versions.

F11 owned supplemental text: ScidVault 6f5dbd5/365d403 maps native Source
and Annotator tags case-insensitively into the canonical attributes, consumes
recognized raw tags, rejects duplicates and conflicts, treats empty text as
Missing, and retains undecodable bytes in scoped provenance plus explicit
Undecodable facts. Other raw tags remain intact. The writer canonicalizes
legacy raw-only inputs and rejects loss of undecodable values. 365d403
[correctness](https://github.com/forceply/scidvault/actions/runs/48248744363)
and [metadata projection](https://github.com/forceply/scidvault/actions/runs/48248744433)
passed. Its four-seed session run [48248744345](https://github.com/forceply/scidvault/actions/runs/48248744345)
has an adverse AMD 9V74 metadata count ratio 1.004244 CI [1.001972,1.008274],
no A/A drift. Opening gains persist; do not waive the metadata count flag.
Common fe1480250f1129d63a877eb0d2e96bff6a4f409d documents the guarantee and
adds a shared conformance utility, without changing core layout or execution.
ScidVault 97f9512f2c7ede3932f4fbf75b800f159c5e881b uses that exact common
source, and exercises two native cycles plus shared expected facts,
reference text equality, presence, absence, negation, undecodable error,
and native header-only unsupported capability checks.
[Exact correctness](https://github.com/forceply/scidvault/actions/runs/48249357282),
[CPU gate](https://github.com/forceply/scidvault/actions/runs/48249357628),
[full comparison](https://github.com/forceply/scidvault/actions/runs/48249357311)
queued. Core [qualification](https://github.com/itshak/chessdb/actions/runs/48249231179)
queued. The existing test pins remain the previous correctness/performance
candidates until renewed coordinated qualification; F11 is not independently
closed yet. Restage the versioned foundation after merging the approved
conformance/documentation change.

CBVault priority remediation:
- Classic isolated attribution [48236900746](https://github.com/itshak/cbvault/actions/runs/48236900746)
  completed both tiers. Rich full retrieval P/A 0.98228, B/A 0.99912,
  C/A 0.99896, D/A 0.96398 CI [0.96133,0.96542], F/A 0.98116.
  Smoke D/A 0.97612 CI [0.97446,0.97701]. D restores unified classic frame
  access and keeps the classic specialized sink. B's native name projection
  is not selected; consolidated 9c858ba failed six of eight paired jobs.
- 7b4d365735b8e6f63f61cd539ee49ff28653cb3d selected classic frame change and
  mapped count extent, preserving positioned fallback. Exact
  [paired](https://github.com/itshak/cbvault/actions/runs/48248828991)
  and [original](https://github.com/itshak/cbvault/actions/runs/48248834172)
  jobs queued/in progress; no acceptance claim.
- 03b78a1ac88a01f72d5b4b8e69327a19a8db81e1 separately experiments with a
  four-byte ordinary native move descriptor, precomputed moves2/source/
  destination/turn, exact reference fallback for special/invalid words.
  All words x five board differential checks include error text;
  checked board transitions remain unchanged. Added lookup table has a
  memory and cold initialization cost, so require complete measurements,
  not just warmed replay. [Paired](https://github.com/itshak/cbvault/actions/runs/48249038533)
  and [original](https://github.com/itshak/cbvault/actions/runs/48249042527)
  pending. No claim of measured speedup.
- bda897b27d9932f5ff4c032990a1ccd0065959b4 independently removes per-wave
  containers for serial position replay and reuses parallel range storage.
  Preserves chunk/cancel boundaries, hit ordering and speculative counts.
  [Original baseline qualification](https://github.com/itshak/cbvault/actions/runs/48249561161)
  pending; must pass correctness/complete gates before adoption.

Do not launch additional large speculative matrices while these are queued.
All worktrees isolated from reviewer; all compilation/test/benchmark work on
hosted CI. No publication, release tag, or performance threshold change.


### First follow-up failures and corrected candidates

- Packed modern 03b78a1 standard seed 4824 failed allocation gates:
  random-moves 116 -> 117, random-PGN 2221 -> 2222, logical-owned
  40661 -> 40662 allocation calls and 17514513 -> 17531077 bytes.
  Do not overlook cold table initialization. e53e8bcb382c0ead40ee9f8f9df68bf280d4a514
  stores the bounded descriptor array in static OnceLock rather than an
  extra heap allocation. This does not erase resident-memory or startup
  costs; both remain relevant. [Paired 48250294852](https://github.com/itshak/cbvault/actions/runs/48250294852),
  [original 48250299362](https://github.com/itshak/cbvault/actions/runs/48250299362).
- ScidVault 97f9512 strict Clippy flagged redundant pattern matching in
  the new test, not a production failure. 53b3eb7bb6d9dcf0412572d79a17f9dd72d8069e
  fixes the lint and adds physical mixed-case and empty-tag tests by
  length-preserving synthetic fixture edits. [Correctness 48250316158](https://github.com/forceply/scidvault/actions/runs/48250316158),
  [CPU gate 48250316280](https://github.com/forceply/scidvault/actions/runs/48250316280),
  [comparative 48250316184](https://github.com/forceply/scidvault/actions/runs/48250316184).
  All queued at checkpoint. Previous 365d403 AMD metadata-count flag
  remains unresolved until exact-head qualification.


## Owner-directed release order and contributor freeze — 2026-12-09

ChessDB transferred to https://github.com/forceply/chessdb with preserved
GitHub repository ID 1486095196. The old URL redirects. Main 566f0fc updates
the existing 0.2.0 documentation and metadata only; do not treat main as 0.3.
The prior source/independent review evidence is retained unchanged.

F11 final candidate ScidVault 53b3eb7 passed
[correctness](https://github.com/forceply/scidvault/actions/runs/48250316158),
[CPU matrix 5/5](https://github.com/forceply/scidvault/actions/runs/48250316280)
and [comparison 2/2](https://github.com/forceply/scidvault/actions/runs/48250316184).
The prior adverse metadata flag was not reproduced in these gates. Common
fe14802 [9/9](https://github.com/forceply/chessdb/actions/runs/48249231179)
passed. Updated source integration 189e831 uses the new native event consumer
and exact corrected SI4 and PlyByte pins, including conformance identity
[48268777509](https://github.com/forceply/chessdb/actions/runs/48268777509).
The CBVault pin is correctness-only, not performance acceptance.

Foundation branch experiment/forceply-030-release-candidate:
b1422e6 [8/8 actual archives](https://github.com/forceply/chessdb/actions/runs/48267363670)
passed with updated repository metadata, F11 conformance, non-yanked Serde
1.0.228 family and resolved Syn 2.0.119. 574986d staging failed because
the initially amended lock retained Syn 3.0.10; corrected via Cargo
dependency resolution and restored actual GigaChess archive registry hash.
ed2fed7 prepares dependency-ordered explicit foundation publication,
requires exact successful archive receipts, tag/main ancestry, enabled
publication variable and actual published GigaChess 0.4.2 checksum.
[New archive qualification](https://github.com/forceply/chessdb/actions/runs/48269250093)
pending. Publication workflow is not yet end-to-end qualified. The previous
single-core publish path is removed in the staged release branch; no tag
or actual upload made. Publication variable remains false. Before merge
and release, reconcile ordinary versioned main CI/downstream manifests
with the final staged 0.3 and GigaChess 0.4.2 identities; qualify actual
native packages separately after foundation release.

CBVault remains the flagship performance priority. 7b4d365 paired failed
3 jobs; original baseline retains classic random retrieval, modern replay,
PGN and stream resource flags. Serial replay bda897b retains flags. The
experimental static packed table e53e8bc caused stack overflow on ordinary
test worker stacks and is rejected. fbd3ca4 replaces the existing heap
table with one compact descriptor table, not a second table or large
static initializer. First paired gate retained a classic random retrieval
flag and six correctness jobs failed a Clippy parity lint. 9bcefd8 fixes
the lint; [paired](https://github.com/itshak/cbvault/actions/runs/48268612791)
and [original](https://github.com/itshak/cbvault/actions/runs/48268617980)
pending. Do not claim performance acceptance.

Contributor readiness: a86c457 introduces isolated demand-driven native
move-event visitor using existing ChessDB MoveEventRef, EventDemand,
SequenceShape, SequenceWitnessRef and typed VisitError. Both native formats
share nested-branch fixtures, actual move action identity, before/after
boards, sequence witnesses, mainline-only demand and visitor failure.
[Qualification](https://github.com/itshak/cbvault/actions/runs/48267614993)
has completed several correctness jobs but retains performance flags.
396745d updates the contributor roadmap and opens
qualify-contributor-search-extension-surface. Generic arbitrary extension
atoms are not executed by the current ordinary planner; demonstrate
native typed operation and composed membership or explicitly scope the
extension boundary before freeze/handoff. Add custom start and special
move event fixtures, resource and independent review. No contributor
contact until published stable base is accepted.

Release order: qualify/freeze documented shared interfaces and contributor
extension boundary; publish independently approved GigaChess prerequisite;
publish ChessDB/core, exec and conformance 0.3.0 in dependency order;
verify real registry checksums and fresh consumer; qualify and publish
CBVault and PlyByte against exact final dependency graph, ScidVault only
under separately approved public scope; contact contributor with tagged
CBVault base, migration, roadmap and performance/capability obligations.
CBVault next breaking minor 0.6.0 is a proposed version, not yet authorized
or staged. No compatibility layer, no threshold relaxation and no
publication before the respective gates. All test execution hosted CI.


## CBVault performance-only follow-up (2026-12-09)

The owner explicitly reiterates that no measured regression is accepted,
even if a different cell improves. Maintain independent original and
consolidated gates, exact output fingerprints, allocation/tail evidence and
cross-platform correctness. Do not waive a flag based solely on A/A drift.

9bcefd8 compact single table: [consolidated 48268612791](https://github.com/itshak/cbvault/actions/runs/48268612791)
17/18, all correctness and MSRV passed; one classic broad/4 scale seed
4824 regression B/A 1.011132 CI [1.007977,1.017453].
Modern random-moves B/A across smoke, rich, standard, scale (two seeds):
0.906634,0.979817; 0.934316,0.951501; 0.974835,0.978287;
0.962014,0.965678. Seven intervals below parity, standard 4824 crosses
parity [0.957695,1.001110]. Allocation calls identical in all eight cells.
Classic broad rich improves 7.60–10.35%, but scale remains a blocker.
[Original baseline 48268617980](https://github.com/itshak/cbvault/actions/runs/48268617980)
11/14, two adverse classic position replay jobs, one cancelled scale
replay job. Classic root/e4 in smoke and standard, 1 and 4 threads,
all positive latency flags, no A/A drift. Do not select as release yet.

New independent candidates from 9bcefd8:
- 524bfb2 retains pre-move role and target identity instead of a Board96
  copy for classic piece-list updates; legality, null, promotion,
  en passant, castling and list failures unchanged.
  [Consolidated](https://github.com/itshak/cbvault/actions/runs/48291184359)
  [Original](https://github.com/itshak/cbvault/actions/runs/48291188643).
  Interim consolidated 12 pass, 3 fail, 3 pending; all three failures
  classic random-moves, CI lower bounds 1.011421 rich, 1.017640 standard,
  1.033244 smoke. Do not adopt this general decoder optimization.
- 0876e5e replaces single tournament memo with two bounded 128-slot
  direct-mapped borrowed-name caches per classic scan chunk. Exact ID
  verification on collision, no owned name copies, positioned fallback
  unchanged. [Consolidated](https://github.com/itshak/cbvault/actions/runs/48291288623)
  7 pass, 11 pending at checkpoint.
- 7348630 selects early-stop demand statically once per position query
  and sets mainline state on branch resume rather than every move.
  Retains checked variation traversal, cancellation, hit rollback and
  ordered delivery. Isolated from general retrieval decoder.
  [Original](https://github.com/itshak/cbvault/actions/runs/48292015260)
  [Consolidated](https://github.com/itshak/cbvault/actions/runs/48292020682)
  queued; no speedup claim.
- c7de633 [classic matched attribution](https://github.com/itshak/cbvault/actions/runs/48291764043)
  compares original e2106f6, preintegration a3b1da7, previous 9bcefd8,
  piece-facts 524bfb2 and name-cache 0876e5e in independently built workers
  on same host. A/A control, 30 randomized blocks, smoke/standard/scale,
  two seeds each, exact fixture hashes and ordered results. Broad,
  random-moves and root/e4 replay at 1/4 threads as applicable. Explicit
  B/P and C/P intervals distinguish true candidate effects from different
  runner/build baselines. Diagnostic only, no replacement of release gates.

Foundation ed2fed7 [archive matrix 48269250093](https://github.com/forceply/chessdb/actions/runs/48269250093)
8/8 passed. Latest source integration 189e831 passed 9/9
[48268777509](https://github.com/forceply/chessdb/actions/runs/48268777509).
CBVault contributor candidate a86c457 passed correctness but failed three
paired jobs. Integrate its additive event surface only into a performance
qualified selected base and repeat exact gates. No freeze, tag, publication
or contributor contact. All development isolated; all compilation and
testing hosted GitHub Actions.


## Selected classic broad-search remediation and consolidated candidate

0876e5eb27af5b1e198483d9a708231dcd86ee32
[consolidated 48291288623](https://github.com/itshak/cbvault/actions/runs/48291288623)
passed all 18 jobs, including every latency/allocation gate and cross-platform
correctness/MSRV. Classic broad/1 B/A smoke 0.82875/0.83558, rich
0.76672/0.85224, standard 0.88491/0.88489, scale 0.84685/0.79365.
Classic broad/4 scale 0.87377/0.81923; all broad intervals below parity.
Select the bounded borrowed-name cache for consolidation, not publication.
The matched attribution [48291764043](https://github.com/itshak/cbvault/actions/runs/48291764043)
has two completed smoke jobs: C/P broad/1 0.937969 and 0.922551,
broad/4 0.961003 and 0.958351. Both seeds independently support the
cache optimization. The smoke seed 4824 also flags C/A random-moves and
position-root/e4 single-thread latency in this diagnostic, so retain exact
full-suite original-baseline qualification. Do not average away this evidence.
The 524bfb2 board-copy experiment failed four consolidated paired jobs;
reject. Its diagnostic B/P random-moves ratios 1.009834 and 1.007102
have intervals above parity, and single-thread replay does not consistently
improve. No general decoder change selected.

7348630 position demand specialization passed all six original-platform
oracles and four original native workloads; original [48292015260](https://github.com/itshak/cbvault/actions/runs/48292015260)
still has two running replay jobs, and smoke modern stream-keys/4
allocation_calls 1647 -> 1649. Consolidated [48292020682](https://github.com/itshak/cbvault/actions/runs/48292020682)
16/18, two broad/4 flags (the borrowed-name cache is not present).
This is not an independently accepted release candidate.

9e9aec01fb4a88fa0ebe303ca1c89421434cd356
experiment/combined-performance-gates combines the 0876e5e cache with
7348630 position specialization (cherry-pick 6bb2a3a), plus a bounded
modern conversion admission pool/ordered ring using condition waits
instead of channel waiters. This addresses observed small allocation
variability; no claim that channel allocation was uniquely established
as the cause. Keep bounded live arenas through delivery, cooperative
external cancellation polling, checked native output and panic wakeup.
Existing modern serial/parallel, positioned, malformed annotation,
cancellation and slow sink/panic tests remain mandatory.
[Consolidated 48296706666](https://github.com/itshak/cbvault/actions/runs/48296706666)
12/18 passed at checkpoint; six completed paired workloads green, both
scale seeds still running, no failure yet.
[Original baseline 48296711651](https://github.com/itshak/cbvault/actions/runs/48296711651)
4/14 passed, remaining pending; no claim of complete gate acceptance.
Do not merge or publish while either exact-head suite is incomplete.

Contributor profile test-only successor 36b0ab71d1f82bb8a703cef8f8787c8ec979ac39
[correctness 48297443881](https://github.com/itshak/cbvault/actions/runs/48297443881)
exercises downstream-defined typed EventCount operation using actual
native moves, extension predicate refusal, callback cancellation, custom
start and null numbering in both formats. The previous 39813b3 run
failed fixture compilation due to a shadowed query variable and missing
VisitError::Request match; fixed. No production query API change here.
The contributor branch is separate from 9e9aec0; merge it only after
correctness and performance evidence, then requalify the actual merged
candidate. No contributor notification yet.

Release preparation: retain qualified ed2fed7 foundation archive
[48269250093](https://github.com/forceply/chessdb/actions/runs/48269250093)
8/8. CBVault's current registry rehearsal still hardcodes 0.5.0 and
ChessDB 0.2.0/GigaChess 0.4.1; update the final versioned candidate to
0.6.0 and exact common 0.3.0/GigaChess 0.4.2 dependencies after selected
source acceptance. PlyByte 0.3.0 development patches still pin older
CBVault/common revisions; resolve exact final native package identities
in dependency order. Do not declare actual registry-qualified driver
archives based on the earlier source qualification. All tests on hosted
CI. No release, tag, or threshold relaxation.


## Focused final classic performance remediation — 2026-12-09

Contributor profile 339330f [48299316783](https://github.com/itshak/cbvault/actions/runs/48299316783)
passed all nine correctness jobs, including normative OpenSpec validation.
This qualifies that isolated extension profile; final merged candidate
must still repeat exact correctness and performance acceptance.

9e9aec0 combined performance candidate [consolidated 48296706666](https://github.com/itshak/cbvault/actions/runs/48296706666)
17/18: scale/4824 classic random-moves latency CI [1.002119,1.037969].
[Original 48296711651](https://github.com/itshak/cbvault/actions/runs/48296711651)
8 successful, 4 failed, 2 incomplete at checkpoint. Standard/19471
classic random-moves CI [1.003642,1.012659]; smoke/19471 random-moves
[1.005503,1.028482]; smoke/4824 stream-keys/1 [1.000558,1.005529];
rich/4824 stream-keys/1 [1.009889,1.012757]. No gate waived.
The previous modern allocation flag was not present in these failed
jobs; do not claim all modern gates complete until pending jobs finish.

New isolated candidates, each based on 9e9aec0:
- da3cfc471c79457bc951426af05ec679f447dc73 specializes keyed classic
  mainline streaming without predicates. Root key and checked alternative
  traversal retained, cached keys only on mainline, branch resume
  switches sink state once. [Original 48302459844](https://github.com/itshak/cbvault/actions/runs/48302459844)
  9/14 passed at checkpoint, no flags yet.
- 10fd9ba6d5ead06e2bc59f718c9fcbaa6be8c962 precomputes one-byte
  classic compact move descriptors in 1024 bytes of immutable static data.
  No additional heap allocation. Existing board legality, piece lists,
  special codes and error semantics remain checked. Test-only old
  decoder checks all 256 code values on five distinct boards, including
  error details and missing castling-right state.
  [Consolidated 48302607777](https://github.com/itshak/cbvault/actions/runs/48302607777)
  and [original 48302613630](https://github.com/itshak/cbvault/actions/runs/48302613630)
  in progress; no speedup claim.
- 2e06db2b42fc368cdbfe65975b4c179933fb4a4a specializes ordinary
  one/two-entry numbered non-pawn piece list lookup, preserving ordered
  promoted-extra lookup and first-match semantics. Exhaustive lengths,
  shifted slot values and square identities in differential unit test.
  [Original 48303089264](https://github.com/itshak/cbvault/actions/runs/48303089264)
  queued.
- 6575035ea094f21b65fd371edc624c5e52bc8b43
  [48302786788](https://github.com/itshak/cbvault/actions/runs/48302786788)
  independently builds original e2106f6, current 9e9aec0, keyed sink
  da3cfc4 and static table 10fd9ba. Identical native worker, fixture
  hashes, A/A, 30 matched randomized blocks, two seeds per four
  corpora, random-moves and stream-keys/1/4. Diagnostic B/P and C/P
  intervals do not replace strict release gates.

Prior matched attribution 48291764043 four completed smoke/standard
jobs supports borrowed name cache for broad scans; general board-copy
candidate remains rejected. Results vary with runner/build layout;
do not treat statistical inconclusiveness as proof of a speedup.
No new speculative matrices until current evidence can be inspected.
No local builds/tests, no release, no publication or performance waiver.


## Classic keyed-stream selection and narrower retrieval candidate

The first three completed matched attribution jobs [48302786788](https://github.com/itshak/cbvault/actions/runs/48302786788)
establish da3cfc4 relative to 9e9aec0 (B/P):
- Smoke 19471 stream-keys/1 0.962324 CI [0.957890,0.968247];
  stream-keys/4 0.973097 CI [0.965428,0.981600].
- Smoke 4824 stream-keys/1 0.964581 CI [0.960758,0.967162];
  stream-keys/4 0.960686 CI [0.943211,0.979064].
- Rich 4824 stream-keys/1 0.983661 CI [0.973892,0.986940];
  stream-keys/4 0.990942 CI [0.980295,1.003667] (inconclusive).
The rich random-moves latency remains adverse versus historical A for both
P and B, with no established B/P effect. The keyed sink does not solve
random retrieval. Original [48302459844](https://github.com/itshak/cbvault/actions/runs/48302459844)
11/14 passed, including all six platform oracles, four native jobs and
smoke replay; three replay jobs incomplete. Select for further experiments,
not final acceptance.

Reject global static classic descriptor 10fd9ba: consolidated
[48302607777](https://github.com/itshak/cbvault/actions/runs/48302607777)
has adverse classic random-moves on rich and smoke/19471, including smoke
CI [1.040502,1.059550], plus standard/4824 failure. Original
[48302613630](https://github.com/itshak/cbvault/actions/runs/48302613630)
smoke/4824 stream-keys/1 [1.017434,1.032980], position-root/1
[1.046843,1.061538], position-e4/1 [1.033090,1.064806]; rich and scale
native jobs also failed. Matched C/P single-thread streaming adverse on
all three completed diagnostic jobs. Exact correctness does not imply
acceptable performance. Leave branch as historical evidence.

9c11e0012e697dbf56bc452c3c475c9268df7bc4
experiment/classic-mapped-name-projection starts from da3cfc4, not the
rejected descriptor. Resolve classic unsigned entity IDs together in
the existing public resolve_names interface; retain generic fallback.
Mapped with_name_fields reads the validated record directly without the
positioned-read helper's 128-byte stack scratch; positioned fallback,
deleted/blank handling, width validation at open, ID range and encoding
unchanged. This differs from the previous 9c858ba header-only experiment
by specializing the underlying mapped record access, but is not presumed
faster. Existing mapped/positioned parity tests are mandatory.
[Consolidated 48305039657](https://github.com/itshak/cbvault/actions/runs/48305039657)
and [original 48305046185](https://github.com/itshak/cbvault/actions/runs/48305046185)
queued. Piece-slot prefix 2e06db2 [48303089264](https://github.com/itshak/cbvault/actions/runs/48303089264)
5/14 passed at checkpoint. Do not combine it before measured evidence.
Previous source-hint experiment f6a6874 failed three benchmark jobs
[48249926648](https://github.com/itshak/cbvault/actions/runs/48249926648);
do not revive it without new evidence.

No new speculative matrices while these run. Preserve exact historical
baselines and all per-cell gates. No publication until combined source
and actual release dependencies have passed. All testing hosted CI.


### Final retrieval stage attribution and latest receipts

Fourth completed diagnostic cell rich/19471 in [48302786788](https://github.com/itshak/cbvault/actions/runs/48302786788)
confirms keyed sink da3cfc4 against 9e9aec0: stream-keys/1 B/P
0.986424 CI [0.985351,0.987333]; /4 0.989387 CI [0.982789,0.997680].
Static descriptor C/P single-thread streaming 1.013009 CI
[1.011786,1.014164], random-moves 1.005295 CI [1.000216,1.011638];
retain rejection. All four completed smoke/rich diagnostics support
keyed single-thread improvement.

The classic core decoder, piece-list source, start decoder and classic
move-frame parser are source-identical between e2106f6 and 9c11e00;
both use the same registry GigaChess 0.4.1 checksum and fat LTO,
one codegen unit, panic=abort. This does not establish identical
generated machine code. The earlier classic attribution showed replay
variation even when a patch targeted frame access; therefore do not
attribute all measured timing changes to the nominal edited function.

New 4e5f3f79aa74b71679b86863adce6b6b4d9c250d
[48306367752](https://github.com/itshak/cbvault/actions/runs/48306367752)
is a focused two-tier stage diagnostic, not another production optimization
or replacement release gate. A historical e2106f6, P da3cfc4, B 9c11e00,
C B with ordinary historical no-key sink restored, D B with historical
NameBuf append restored. All five independent release builds use the
same probe, fixture hashes, 30 randomized blocks, pinned CPU and A/A
control. Compare header, frame, preloaded replay, decode and full
retrieval stages; verify the existing move fingerprint and a separate
resolved text/FEN fingerprint for every observation; retain source
patches, dependency locks, binaries' hashes and symbol sizes.
Use results to select an actual causal change rather than repeatedly
reworking the validated inner decoder.

Latest observed CI: keyed 12/14 with no failures, piece-slot prefix 7/14
with no failures, mapped-name consolidated 6/18 and original 4/14 with
no failures, final matched attribution 4/8 passed, new stage diagnostic
2 queued. All incomplete; no regression-free release claim.
No additional production edits or release tags. No local tests.


### Final stage findings and cold-path experiment

[48306367752](https://github.com/itshak/cbvault/actions/runs/48306367752)
completed 2/2. Exact native move fingerprints and resolved text/FEN
fingerprints match across all five independently compiled arms.
Mapped-name candidate B=9c11e00 versus original A=e2106f6:
full smoke 0.95294 CI [0.95068,0.95680]; rich 0.96494 CI
[0.95471,0.98342]. B/P versus keyed da3cfc4: smoke 0.97139
CI [0.96680,0.97211], rich 0.97736 CI [0.96305,0.99215].
Restoring the old no-key sink C worsens replay relative to P:
smoke 1.01622 CI [1.01308,1.01974], rich 1.02784 CI
[1.01940,1.03728]. Retain specialized no-key sink.
Restoring the old NameBuf append D is slower in full retrieval than B
by point estimate on both corpora; there is no direct D/B interval,
so do not claim statistically established D/B superiority.
Rich header A/A drift [1.00852,1.03827] precludes strong claims
about tiny header-only differences; full retrieval A/A crosses parity.
Stage probe is independently compiled and not the complete native
workload worker. It cannot waive the consolidated smoke/19471
random-moves flag [1.005161,1.018993] in
[48305039657](https://github.com/itshak/cbvault/actions/runs/48305039657).
At checkpoint 11 passed, one failed, six incomplete; original
[48305046185](https://github.com/itshak/cbvault/actions/runs/48305046185)
6/14 passed, eight incomplete.

8774a60cbbc6718b5cc266e509a590368aa2018c
experiment/classic-cold-error-paths builds from 9c11e00. Explicit cold,
non-inlined, non-generic diagnostic formatting helpers for illegal
moves, own-piece destination and missing compact piece number, instead
of embedding those format paths in each replay monomorphization.
Identical rejection predicates, error fields, text and checked transition
ordering; no changes to wire decoding or legality. Intended to reduce
instruction footprint and sensitivity to surrounding generated code;
this is a hypothesis until benchmarked.
[Consolidated 48308382107](https://github.com/itshak/cbvault/actions/runs/48308382107)
and [original 48308388245](https://github.com/itshak/cbvault/actions/runs/48308388245)
queued.

Piece-slot prefix 2e06db2 smoke/4824 stream-keys/1 adverse CI
[1.005076,1.010262]. Reject as universal replay optimization.
Requested cancellation of remaining jobs for this rejected candidate
48303089264 (7 pass, 1 fail, 6 incomplete), rejected compact descriptor
48302613630 (6 pass, 5 fail, 3 incomplete), and rejected board-copy
48291188643 (7 pass, 6 fail, 1 incomplete). Retain completed failure
evidence; no cancelled run can count as accepted. This decision reduces
queue pressure, does not alter a single gate. All other selected or
attribution runs continue. Keyed original 12/14, no failures, still
two replay jobs outstanding. No final candidate accepted or published.


### Keyed candidate near-complete original gate; cold-path interim evidence

da3cfc4 [original 48302459844](https://github.com/itshak/cbvault/actions/runs/48302459844)
13/14 passed, no adverse flags, only scale/4824 replay outstanding.
All six platform oracles and four native jobs completed. Classic
random-moves B/A smoke 1.002229 CI [0.996891,1.005515] inconclusive,
rich 0.995903 CI [0.994138,1.003680] inconclusive,
standard 0.996808 CI [0.992158,0.998831], scale 0.989358
CI [0.985830,0.995790]. Do not call the inconclusive cells proven
improvements. Completed replay cells:
- Smoke stream-keys/1 0.984947, /4 0.971861; position-root/1
  0.988343, /4 0.983188; position-e4/1 0.992089, /4 0.984391.
- Rich stream-keys/1 0.970950, /4 0.952089; position-root/1
  0.989850, /4 0.976876; position-e4/1 0.989582, /4 0.975311.
- Standard stream-keys/1 0.980568, /4 0.972517; position-root/1
  0.986671, /4 0.976822; position-e4/1 0.987085, /4 0.977253.
All listed replay B/A confidence intervals below parity.
Original gate A/A controls remain recorded (scale native 1,
smoke native 1, standard replay 2); no flag waiver.
Dispatch exact keyed source consolidated
[48310668392](https://github.com/itshak/cbvault/actions/runs/48310668392)
to qualify both baseline families. This is a credible alternative to
the later cold candidate, not a release acceptance or repeat-until-green.

8774a60 cold diagnostic formatting [48308382107](https://github.com/itshak/cbvault/actions/runs/48308382107)
10/18 passed with no failures. Completed paired smoke/19471 classic
random-moves B/A 0.977249 CI [0.952356,0.994041], rich/4824
0.971010 CI [0.964716,0.978019]. In the prior mapped-name candidate
smoke/19471 had a confirmed regression; this exact cell is green
on the cold candidate. Independent runs cannot establish direct
cold/mapped causal ratio. Broad/1 remains improved (smoke 0.788238,
rich 0.805461); broad/4 smoke 0.798540, rich 0.915006, all four
intervals below parity. Original cold
[48308388245](https://github.com/itshak/cbvault/actions/runs/48308388245)
3/14 passed. Retain active exact-head gates.

Mapped-name predecessor [48305039657](https://github.com/itshak/cbvault/actions/runs/48305039657)
15 pass, 1 fail, 2 incomplete, original [48305046185](https://github.com/itshak/cbvault/actions/runs/48305046185)
7 pass, 7 incomplete. Matched attribution 6/8. No production edits
in this iteration, no additional speculative benchmark matrices.
Select only after both complete suites and merge contributor profile
then repeat exact source/registry dependency qualification.
No release publication or threshold changes.
