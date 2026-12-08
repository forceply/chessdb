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
