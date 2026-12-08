# Design

Audit the final reviewed matcher. Evaluate a first-class membership scope primitive instead of manufacturing placeholder path/ply attachments; preserve Unknown and actual occurrence attachment semantics. Benchmark pre-folded text observation only if canonical normalization is preserved. Keep native packed metadata extraction and native planning; use shared facts, dates, scores, sorting and cursors. Investigate codegen/link/layout variation and optional reference feature effects. Standardize accelerator preparation/admission only if multiple drivers demonstrate need, never require common cache layout or orchestration.

Use exact source revisions, lawful identical workloads and independent membership/witness/facts/error parity. Same runner/compiler, A/A and paired A/B, median/p95, allocation/RSS and build vs steady state. Reject credible regressions absent owner approval. Update this living backlog with origin evidence, applicability, experiment and disposition.

Status: WORK IN PROGRESS; not a release dependency. Evidence: [ScidVault 609d077](https://github.com/forceply/scidvault/blob/609d07720d64ffd145c8c6f5e4ff24432c1eb3d2/docs/qualification/native-performance-refinement.md), [independent run 48014570927](https://github.com/forceply/scidvault/actions/runs/48014570927), [comparative run 48011190082](https://github.com/forceply/scidvault/actions/runs/48011190082).

ScidVault's membership-only scope representation replaces a 24-byte target descriptor with one byte on 64-bit, preserving real paths for witness delivery. On rich 1k games, any-text 31.080→27.834 ms, absent-text 39.969→38.516 ms, mixed scopes 44.765→42.867 ms, exact parity. Demand-directed text decoding avoids work for kind-only queries. Shared date, rating facts and sort/cursor semantics work with native projections. A handle-owned prepared accelerator improves scoped queries; storage layout and invalidation remain driver concerns. No speedup is presumed to transfer.

## 2026-12-08 incremental findings (WIP)

F07: native sorted posting intersection for two positive name clauses. Keep shared Boolean, missing/undecodable and cursor semantics; no common postings layout or mandatory shared intersection. Audit whether independently reusable preparation/compiled predicate primitives reduce redundant evaluation without regressions. F08: shared performance comparisons require one explicit representable logical corpus; never conflate source-prefix data with modified benchmark metadata.

Origin and status: https://github.com/forceply/scidvault/blob/38fd0b9fd371a4f07b04ffd58b2b10f43d80d6e5/docs/qualification/cross-library-performance-ledger.md


## Follow-up: F09 and F10 (experimental, not accepted)

F09: one-pass annotation + mainline position membership, reusing the existing matcher and ReplayState. On the official local 1,339-game SCID fixture, absent-text OR position 31.671→16.662 ms; negated absent-text AND position 30.077→16.886 ms; selective annotation conjunctions regress roughly 2–3%. Exact result/error parity; do not force fusion universally. Evaluate cost/selectivity and retain annotation-first short circuit when advantageous. Preserve malformed inventory errors, Unknown, Boolean error precedence, cancellation, actual witness paths and variation-local state. Larger independent corpora pending.

F10: verified standard-start mainline home-pawn departure sequence, nine bytes/game. Derived by full legal replay; all 1,339 local sequences matched SCID's meaningful stored summary. Initial search 11.463→11.770 ms (regression, no exclusions), e4 11.793→2.218 ms (1070 excluded), d4 12.407→7.744 ms (443 excluded), c4 12.363→1.103 ms (1216 excluded), e4-e5 11.640→0.827 ms (1240 excluded). Build 14.190 ms, 12,051 retained bytes. Only exact mainline membership tested, no automatic pruning or raw-index trust. Unknown/custom starts remain candidates; source identity, prior complete physical validation, budget and invalidation essential. These are ScidVault-local diagnostics, not recipient performance claims.

Consider a reusable scope-aware monotonic reachability/exclusion primitive only if it is independently useful to several drivers; no common cache representation, no mandatory fusion/planner. Existing ReplayState and semantic exclusion contracts should be audited first. F07 real 100k intersection passed; native candidate selection with shared semantics remains preferred.

Evidence: https://github.com/forceply/scidvault/blob/c8785f3e7c554f2cac3c83f7d2a49667c0996490/docs/qualification/cross-library-performance-ledger.md


### F10 refinement: validate native evidence once, retain a certification bit

ScidVault's local 1,339-game research comparison verified all meaningful native home-pawn departure sequences against complete physical replay. Reusing the original native index with a per-record certification bitmap retains 168 bytes rather than 12,051 bytes for copied sequences. Build 13.552 ms (both research representations); bitmap e4 12.495→2.259 ms, c4 12.084→1.088 ms, e4-e5 12.324→0.828 ms. Unconditional pruning of the initial position regresses; direct initial-existence proof for fully validated standard-start records reduced 11.531 ms to 0.018807 ms. Exact membership only, no continuation or witness claim. This is a local experiment, not a release capability. Where equivalent native evidence already exists, investigate certification rather than copying summary data; never trust stale native fields, and bind certification to verified immutable source or transactional generation. Unknown, mismatched, custom and corrupt records cannot be excluded by such a certificate. Audit existing mechanisms first and require paired independent qualification. No mandatory shared layout. [Origin](https://github.com/forceply/scidvault/blob/49474b5e7039b095a42f8e182241bc3f7b437286/docs/qualification/cross-library-performance-ledger.md).


### F09/F10 qualified large-corpus research and scoped driver integration (WIP)

ScidVault 100k real corpus run 48020356587: all 100k native home-pawn sequences verified; 12,504 B bitmap, 421.724 ms combined research build. Bitmap e4 419.824→257.381 ms, d4 416.652→107.684, c4 408.590→18.105, e4-e5 416.767→154.266; exact parity. Fused mixed queries: selective annotation AND regress 1–2%; absent OR and negated absent AND improve about 47%. Rich 1k any-text AND improves 67.238→42.574 ms; absent AND regresses 60.468→61.229. Preserve adaptive/selectivity policy; fusion remains experimental.

Integrated source-bound certification into explicitly prepared immutable ScidVault handle (not auto-built; not release-qualified). Local real file-backed 1339-game sessions, build 16.948 ms, 168 B: exact e4 count 14.288→2.574 ms, c4 14.256→1.229; opening e4 count 17.700→3.509, c4 15.115→1.311. Exact initial membership count 16.095→0.049851 ms. Actual opening rows and witnesses never fabricated from summary evidence. Wrong summaries/custom starts remain unpruned, corrupt body aborts preparation, deleted records not certified. Source must be immutable by contract. Use a small retained certificate only when existing native evidence is independently validated; mutable storage must bind validity to generation. Audit existing equivalents first.

Million-game run 48017187185 passed at 38fd0b9, exact 66,636,922 move fingerprint, paired physical scan B/A +0.43% vs A/A +0.23%, window +0.08% vs A/A +0.05%; no established regression or speedup. Prepared both-player count 117.207 ms→16.210 µs, player/event count 117.332 ms→12.320 µs (one and 15 matches); build 33.310 ms, 13,161,932 B. Corpus projection receipt confirms 1M distinct Site URLs versus SCID4 limit 524287; use identical projected logical inputs for cross-driver comparisons. No production normalization. [Origin and raw evidence](https://github.com/forceply/scidvault/blob/cf29b7d0e36bfbfa64fefe95b3af141249e9b5a3/docs/qualification/cross-library-performance-ledger.md).

ScidVault currently derives target pawn masks from the pinned ExactPosition key layout. Evaluate a directly usable canonical pawn-mask accessor if useful and zero-cost; re-audit on official release, do not mandate a shared accelerator.
