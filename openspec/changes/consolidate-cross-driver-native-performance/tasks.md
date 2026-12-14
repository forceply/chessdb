## 1. Foundation Specification and OpenSpec Reconciliation
- [x] 1.1 Recover `prepare-opening-explorer`, `research-boolean-mainline-exhaustion`, and `share-native-performance-findings` with explicit traceability to `consolidate-cross-driver-native-performance`.
- [x] 1.2 Validate OpenSpec artifacts strictly (`openspec validate consolidate-cross-driver-native-performance --strict`).

## 2. ChessDB 0.4.0 Core, Exec, and Conformance Implementation
- [x] 2.1 Advance workspace manifests and `SupportedProfile::experimental` to `0.4.0` while preserving `gigachess 0.5.1` (`default-features = false`), `rust-version = "1.88"`, and `#![forbid(unsafe_code)]`.
- [x] 2.2 Add `Profile::PreparedOpeningExplorer`, `OpeningPreparationLimits`, `PreparedOpening`, and `PreparedOpeningExplorer` in `chessdb::read`, `PreparedOpeningRows` / `PreparedOpeningRowsBuilder` in `chessdb-exec`, and `GoldenPreparedOpening` / `check_prepared_opening` in `chessdb-conformance`.
- [x] 2.3 Remove false `needs_checkers` demand from `BoardAtom::Exact` and optimize `ExactPosition::holds` early rejection.
- [x] 2.4 Implement flat seven-state Boolean replay termination in `ReplayPlan` / `ReplayState` plus stack-resident `MainlineKernel`s (`MaterialExistence`, `FragmentExistence`, `ExactExistence`, `CombinedFragmentMaterial`) and zero-copy `observe_board` / `advance_move`.
- [x] 2.5 Implement `CompiledDateRange::evaluate_ymd` and `annotation::Demand::{NONE, union}` + `ReplayPlan::annotation_demand`.

## 3. Cross-Driver Integration and Downstream Proof
- [ ] 3.1 Integrate `ChessDB 0.4.0` and implement C1/C4/C6/C8 optimizations (OPT-1..OPT-8, CR-6, `PreparedOpeningExplorer`) in `CBVault 0.6.0`.
- [ ] 3.2 Integrate `ChessDB 0.4.0` + `GigaChess 0.5.1` and implement C4/C6/C7 optimizations (`codec.rs` traversal recovery, `evaluate_ymd`, `PreparedOpeningExplorer`, public `0.2.0` reader/writer API) in `ScidVault 0.2.0` without modifying frozen `review/phase2-engineering-acceptance`.
- [ ] 3.3 Integrate `ChessDB 0.4.0` and native posting-backed `PreparedOpeningExplorer` (with mutation generation invalidation) in `PlyByte 0.3.0`.
- [ ] 3.4 Verify single nominal `Board96` / `ChessDB` type identity in `PlyBridge` and establish `BlindBase` interactive prepared-explorer proof.

## 4. Hosted Qualification, Registry Rehearsal, and Engineering Dossier
- [ ] 4.1 Execute GitHub-hosted Actions correctness matrices, paired A/A2/B performance benchmarks, and 7-job staged release archive rehearsal.
- [ ] 4.2 Produce the consolidated ForcePly engineering dossier and independent review package.
