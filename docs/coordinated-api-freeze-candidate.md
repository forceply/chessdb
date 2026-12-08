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
