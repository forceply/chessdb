# Design and release decision record

## Immutable starting points (not final accepted releases)

| Component | Candidate | Evidence |
|---|---|---|
| GigaChess 0.5.1 | 76dab009047e4e852b204f230fa4eb25ac49e82c | Already published; verify registry identity |
| ChessDB 0.4.0 | e8856463a7ee4feb62f78c89b845f27974633df3 | 49148317758, 49148317613 green |
| CBVault 0.6.0 | 35092e52d84cd56a3a60df6f1793c124e182b746 | 49146434547, 49146436120 red; 49146434429 green |
| ScidVault 0.2.0 | 8daf0eb3c2f951b92fbd5de38d03b013cdaf07da | 49148242491 outstanding; 49146177781 completed green; 49146178570 writer lockfile failure on preceding candidate |
| PlyByte 0.3.0 | 45109f784645cf93b47989b710dc7fddb27d919d | 49148313943 green; 49148313930 and 49148313928 red |
| PlyBridge proof | 989b676618e1334b0a3f393ad0f4203a0e2681d5 | Reverify against final archives |
| BlindBase proof | bca5e43ba3b4bba18f9a625c14b619700b083b70 | Reverify against final archives |

Authoritative original review (private) revision 103640d4208b6e8d712b32c98863ca4b43b18e20, SHA-256 f75d26eac48763d059dd4f26047a24f8e1c24fc1053d35bd1bc85dccf2dc77ae. Export the complete new engineering dossier and rehearsal receipts to the authorized private review location; keep private paths, proprietary inputs and private evidence out of public repos. Cross-reference existing decisions rather than copying restricted material.

## Hard release gates (not waivable under this change)

- No unresolved correctness, loss of data/annotation coverage, invalid cursor or snapshot behavior, missing cancellation, malformed-input errors, unsafe source mutation, incorrect order or membership, unlicensed material, clean-room breach, packaging failure or API compatibility failure.
- All relevant platform/MSRV 1.88, lint, docs, public conformance, fault/durability, fuzz and fixture checks must run and pass. Infrastructure failures must be repaired/re-run, not relabeled as passes. Intentionally unsupported capabilities must be documented and return the existing typed error, never a fabricated result.
- Preserve one nominal Board96/moves2 and ChessDB identity; only the central foundation agent modifies shared contracts. Freeze current unified API except necessary correctness repair approved before freeze.
- Check exact final source, lockfiles, artifacts and registry-only consumer graph; no production git/path overrides, duplicate foundational types, nonpublish fixture dependencies or missing required CLI archive.

## Bounded remediation (proposal default: two focused candidate rounds)

Round 1: correct known failures and attribute expensive native operations. Round 2: validate targeted fixes, simplify/revert losing optimizations or choose best qualified path. Do not start another unbounded optimization campaign. After two rounds return a specific owner decision list; mandatory gates still block a driver until resolved. A bounded round is a coherent candidate plus completed hosted receipts, not a time limit or a promise that all jobs finish.

CBVault: retain historical CLI recovery (256 cells, zero adverse timing flags, 131 RSS flags) and material improvements. Restore or recover specialized Date/Score pagination, then attribute remaining 85 latency, 34 allocation-count and 32 allocation-byte flags across 160 native cells; 3.41M included. Investigate actual text/data/heap/stack/mapped residency via controlled same-runner measurement; reported RSS reaches 342 KiB / 5.32% (not merely 60–150 KiB). Preserve positioned memory budgets. Test adaptive/batched prepared header retrieval or ordinary fallback for dense positioned root (reported 0.47x); avoid changing contract or hiding cost. Keep native replay optimizations only where semantic parity holds. Keep ordinary historical, native, CTG and prepared-explorer workloads distinct; do not average away regressions.

ScidVault: confirm exact new explorer 1M and all required matrix results; regenerate logical-writer lockfile and rerun fault test, preserving Phase 2 freeze and clean-room boundaries. C++ throughput gaps are comparative findings, not automatic release blockers if required correctness and agreed performance gates hold. Do not weaken validation.

PlyByte: regenerate research consumer lockfile with final identities; fix rich oracle Python TypeError. Reconcile 8,893 annotation code-39 items and different normalized-tree fingerprints by independent source semantics, compare complete records and coverage, and justify any oracle update with reproducible evidence. Rerun durability/physical recovery and benchmark lab. Keep LMDB 1.0.3, layout and transactional guarantees unchanged.

## Exception discipline

Existing gates remain unchanged and raw failed receipts stay red. A separate release disposition ledger maps each failed/inconclusive cell to exact baseline/candidate, workload, format/mode, size, seed, metric, absolute and relative delta, CI and A/A control, cause or explicitly unresolved cause, affected consumers, mitigation, follow-up issue and review sign-off. Group only demonstrably identical causes and bounded maxima; list every cell. Small fixed code footprint changes or slower optional prepared mode may be considered if independently measured and non-semantic. No exception for unexplained material performance losses without explicit owner assessment of measured impact; no aggregate score to offset a regression. No blanket percentage or permanent gate relaxation. The owner approves or rejects each proposed bounded exception against an immutable candidate. An approved exception applies only to that release; publish known limitations and retain the original gates for subsequent releases. If unresolved hard gates persist, release independently ready foundation/drivers only after separate owner authorization and verify dependency order.

## Publication sequence

First stage a complete ephemeral sparse registry and build/test external consumers from exact intended archives (including CLI binary invocation and version). Include all 14 new archives plus published GigaChess 0.5.1. Prepare source commits with registry requirements and no development overrides; use temporary rehearsal configuration outside released manifests. Record source SHA, manifest, lockfile, normalized archive member hashes, archive SHA-256, toolchain and receipts. Verify final publication bytes or explain deterministic packaging metadata differences and reapprove. Independent reviewer signs exact revisions, all hard gates, exception ledger and package inventory. Owner explicitly authorizes exact package list and hashes.

Publish ChessDB -> Exec -> Conformance first; verify registry bytes and clean external resolution. Then CBVault Format -> Chess -> library -> CLI; ScidVault; PlyByte Core -> LMDB sys -> Heed3 -> Index -> Native -> facade, checking actual dependency graph and registry checksums at each step. Do not dispatch credentials-bearing release jobs before approval. Use established tag/publish workflow only after reviewing its version/authorization semantics. Stop on failure or checksum mismatch; record partially published state, do not overwrite immutable versions, do not yank automatically. Re-run registry-only qualification and downstream proofs; reconcile tags, releases, changelogs and public migration guides. Never silently change main, release tags or published dependency requirements.

## Contributor boundary

CBVault focused companion change owns documentation, a frozen API/CLI/semantic baseline, public API diff/compile fixtures, PR checks, extension routing and migration guide. Freeze the accepted 0.6 contract before welcoming changes against it; preserve ADR-008 for deliberate future minor versions but no accidental break in normal PRs. Shared changes go to ChessDB/GigaChess first; drivers retain native freedom. Maintainers enable branch protections after validating contributor CI from a fork without private credentials. New contributors can use synthetic and redistribution-approved fixtures and documented commands, not private data. Explicitly separate API additions from intentional future breaking changes.
