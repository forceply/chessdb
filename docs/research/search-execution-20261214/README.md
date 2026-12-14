# Search execution research — engineering checkpoint (2026-12-14)

Disposition: HOLD publication; qualified experimental work, not final independent acceptance.

## Immutable sources and runs
- Published ChessDB 0.4.0: 86bdaeb75f037595f6a580a410e8b636ea8bb2b3.
- A03 first screen 9e418d375b38324ef3152eecff5c471c0cb78b54, run 49242745368, artifact 16729583015.
- A03 refined 5b1bf0ca5b3f4bef81f6f057b98f1c8da4306d53, run 49243703865, artifact 16730329228.
- A04 isolated ee1998d38abed213eb49f00f896c809979600bf5, run 49244333655, artifact 16731050851.
- A03/A04 consolidated e26e1b03dec1fecbd06bca6d684afa2c680927b3, run 49244800431, artifact 16731375587; all nine synthetic cells and standard cross-platform qualification passed (49244800481).
- Native CBVault dependency-only screen 85c2829586eab611fedc8451f89113f012247377, run 49245140584, artifacts 16730548700 (25k), 16731925449 (100k), 16731921608 (1m); 66 cells passed. CBVault annotated tag object 620a5f4ac15424bd1d04af1b5082064a3e055a43 peels to 1833ee88e2c6ceab53e8ad470e2fe2abadc0e4a9. Do not mistake the tag object for a commit.
- Sparse matcher 882339ad0c8d5fd158530cdccf9c524123cbb407, run 49245474534, artifact 16731622147; native isolation 5ee266aa37acc07896894223e54166db1fa4f558, run 49247471628, 100k artifact 16730804764; 1m not yet dispositioned at checkpoint.
- First-occurrence probe and CBVault adapter b885a20aa47c170159792434e22855d7f89d7c8c, correctness run 49247805197 passed; explorer run 49247805362 artifacts 16732438100 (25k), 16731378597 (100k); 1m outstanding at checkpoint.
- Current-driver conformance initial 11f99cdcc28fccdf3b77d6fc9239c674a9e4fcb5 rejected by strict identity check because annotated tag objects were supplied. Corrected 47619f97654a85ee94c7b8b21a69e9a0cb3a3bee run 49248467245; pending. Pins: CBVault 1833ee88e2c6ceab53e8ad470e2fe2abadc0e4a9, PlyByte 144ceb4d46cb33a58144737b9460dc2b31a4d612 (production source a2e924631f4fe0a6c4752b84762916b9a9f90cd3), ScidVault 689aedfc2c05d72fe569c0195e309b586d9c8fd4.

The JSON files in this directory are exact structured summary rows recovered from the job logs. They are not substitutes for the raw samples, manifests, member hashes, locks or binary identities stored in the run artifacts.

## Opportunity inventory and current disposition
- Query compilation: existing single-clause exact/material/fragment and independent fragment+material kernels retained. Compilation now stores target reachability and lane masks; duplicate capability validation and compilation allocation attribution outstanding.
- Eligibility/metadata: existing header-native and prefix execution retained; exact membership no longer scans unreachable suffixes. Native pre-body decisions remain a driver responsibility. Full metadata/annotation decode counts outstanding.
- Boolean execution: 64-bit active/found/impossible masks and projection masks; fused optional stop API. Native generic ID-only path avoids ordinary persistence for length one; witnessed/variation/terminal paths retain full semantics. Existing expression evaluation and error order preserved. Independent old-stop oracle tested; further independent complete oracle on all richer corpora outstanding.
- CompiledBoard and ReplayState: exact necessary bounds implemented, immutable compiled target, irreversible epoch reuse; no changes to Board96/moves2. Public methods are additive, not a storage contract. Formal API inventory and allocation measures outstanding.
- Reachability: home pawn non-reversal, total men/pawn monotonicity, promotion budget per role, variant and lost rights. Custom own-back-rank pawns conservatively disable material/pawn proof. Side-to-move equality is not a future-impossibility rule. No branch-global inference across siblings. Target-specific pawn geometry, joint promotion budget and surviving rook identity beyond current implementation remain research. Agent 1 already owns the joint promotion and castling mechanism.
- Fragment matching: sparse selector compilation with independent square oracle, retains required/excluded/alternative and mirror semantics. 100k native improvement ~12–23% on fragment/mirror, ~9% combined; small annotation adverse cells (+0.8%, +1.1%); one opening cell inconclusive A/A2 variation. Do not call every control a win.
- Material cache: existing material/count epochs retained. CBH 100k material +1.4% in initial native matrix; sparse screen isolated material improvement but cross-run absolute timing not comparable.
- Persistence/window/variation/witness: existing ordering, endpoint inclusion, move labeling, terminal and branch semantics retained; no blanket variation pruning. Branch-local skip requires traversal/anchor and validation proof.
- Count/page/cursor: existing native rank/count separation preserved; real corpus exact ordered membership digests, counts, first and subsequent pages and sampled witnesses passed. Further rank/collector redesign not yet measured.
- Opening/prepared explorer: reusable ExactPositionProbe and disposable CBVault adapter; same-dependency A/A2/B tests isolate driver change; complete first-hit rows, continuation statistics and ranked pages audited. 25k, 100k success; 1m pending. Highly selective rated reuse has microsecond-scale adverse results. Prepared reuse is separate from preparation.
- Official SCID: comparable synthetic early-position and native-filter measurements already recorded in PlyByte 144ceb4d46cb33a58144737b9460dc2b31a4d612 docs/performance-0.3.md, run 49198657190. Not a paired comparison with this candidate; no claim of parity with official SCID. Different indexing and validation scope explicitly matter.
- Current-driver conformance and native timing: latest pins re-dispatched; PlyByte/ScidVault end-to-end timing outstanding. CBVault prototype source is patched only in disposable CI checkout. No native index/storage changes.

## Cross-agent handoff
Agent 1 (GigaChess): inspected research/native-replay-reachability at 1a65d47740e5eb60fa82d1606f62a0edfc7921c1. Joint promotion budget and Chess960 castling rook identity belong in reusable chess-state mechanisms. ChessDB's logical ExactPosition is not a Board: prefer a proof API taking immutable required rights/rook squares or a compiled target signature, rather than reconstructing a Board or duplicating algorithms. Coordinate any pawn forward-cone matching proof here before introducing public primitives; validate custom starts and null moves. No independent GigaChess dependency update authorized.

Agent 3 (PlyByte): use e26e1b03dec1fecbd06bca6d684afa2c680927b3 as dependency-only experimental pin; retain native postings, root shortcuts and planner freedom. For fallback first-occurrence replay, prototype b885a20aa47c170159792434e22855d7f89d7c8c ExactPositionProbe: observe contiguous mainline boards, optional transition hint before application, Match supplies current ply and next native word, Impossible skips only a validated suffix, Continue replays. Fresh state per record/sibling. Do not apply mainline proof to other branches. Prefer fused observe/stop where the validated native walker already combines decided and line_exhausted. Do not redesign indexes from this assignment.

ScidVault adapter: validated immutable/certified path may stop on Match/Impossible; uncertified path must preserve suffix validation and cancellation/error semantics. Do not modify clean-room codec based on comparator implementation. First-hit post-board decoder must retain pending match until correct outgoing word or terminal. Driver-specific proof and tests required.

CBVault: research patch ci/cbvault-first-hit-patch.py and worker at b885a20; reproduce exact A/A2/B runs before adopting. Do not merge or publish without integrated tests and review.

## Remaining qualification gates
1. Recover outstanding million-game sparse and explorer results; investigate statistically material adverse controls.
2. Consolidate only accepted improvements and repeat identical real corpus matrix; independent API diff/semver, MSRV, correctness, cancellation, corruption, witnesses and prepared handles.
3. Pair latest PlyByte and ScidVault with candidate dependency and separately attribute adapter changes; compare official SCID only when output and validation scope match.
4. Record allocations, compile/metadata/annotation decode, body access, replayed positions, predicate counts, early-stop reason and prepared explorer costs. Existing timings do not establish all instrumentation.
5. Review stronger upstream proof, test false negatives on adversarial setup/Chess960/promotion/variation cases; no heuristics.
6. Preserve all rejected experiments, failed CI and adverse cells. Independent reviewer must verify immutable evidence; HOLD publication until owner authorizes.

No Mac development, no production branch or package publication, no storage-engine redesign.
