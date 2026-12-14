# Finalize unified ForcePly release preparation and publication

## Why

The unified architecture is implemented and its major benefits have been demonstrated. Repeatedly reopening architecture or blocking a release on every marginal performance variation is no longer productive. The owner directs a bounded final remediation and publication program, retaining the unified API and explicitly recording any acceptable remaining limitations.

## What changes

- Freeze the candidate contract and dependency graph; finish correctness, semantic fidelity, provenance, packaging and contributor readiness.
- Reconcile every previous CR-1..CR-7, OPT-1..OPT-8 and C1..C8 against immutable evidence; do not repeat accepted work without a changed prerequisite.
- Recover material native API regressions in bounded experiments. Preserve the CLI gains and prepared opening contract. Unresolved performance-only findings require an explicit, individually bounded disposition; no silent threshold change.
- Prepare all 14 intended archives (including CBVault CLI), independent review, staged registry-only qualification and dependency-ordered publication after owner authorization.
- Establish the CBVault 0.6 contributor contract: routine contributions must preserve the frozen public surface and behavior. Future intentional API redesign requires separate owner-approved minor-release OpenSpec work.

## Capabilities

- New: coordinated-release-closure
- Coordinates: consolidate-cross-driver-native-performance, finalize-cbvault-060-qualification, finalize-060-contributor-contract

## Impact

ChessDB/Exec/Conformance 0.4.0; CBVault Format/Chess/library/CLI 0.6.0; ScidVault 0.2.0; six PlyByte 0.3.0 packages. Keep published GigaChess 0.5.1. PlyBridge and BlindBase remain downstream integration checkpoints, not automatic publication targets. No change to storage formats, chess semantics, licensing boundaries or frozen Phase 2 history. This proposal is not publication authorization.
