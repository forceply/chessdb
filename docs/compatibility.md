# Provenance and compatibility

ChessDB v0.1.0 extracts the shared source previously called
`chessdb-core-poc`. The authoritative extraction source was PlyByte
[`0d36b30`](https://github.com/forceply/plybyte/tree/0d36b3067bfe9f429ba80cf29b4bb76607020c51/research/shared-api-poc);
its source tree SHA was `53cbbbc4c6a440007b0837784d64bd85e24ab690`.
The filtered history preserves original authors and MIT attribution.
The original repositories retain complete research and benchmark history.

| Component | Qualified source before extraction |
| --- | --- |
| CBVault | [53cf6a9](https://github.com/itshak/cbvault/commit/53cf6a942b778adf5f63550f8d44f273883e3869) |
| PlyByte | [07503cd](https://github.com/forceply/plybyte/commit/07503cd44cb1e180d9be60b4be2f623a12f6568d) |
| GigaChess | [v0.4.0](https://github.com/itshak/gigachess-rs/releases/tag/v0.4.0) (qualified package stage ad4d70b) |
| Original archive rehearsal | [six-platform workflow](https://github.com/forceply/plybyte/actions/runs/47680244047) |

These are historical qualified sources, not claims that the corresponding
CBVault/PlyByte registry releases already consume ChessDB 0.3. The original
standalone CI used these baseline repositories with published GigaChess 0.4.0.
It ran native tests and preserved plain-text/symbol cross-backend annotation
fixtures, verifying nominal type identity. It did not modify downstream
repositories.

| Capability | CBVault qualified baseline | PlyByte qualified baseline |
| --- | --- | --- |
| Annotation inventory | NativeSource | StoredLogical |
| Annotation scopes | Any, Record, MainlineMove, VariationMove | Any, Initial, MainlineMove, VariationMove |
| Text and symbols | Supported verified modes | Supported stored modes |
| Recognized structured kind presence | Supported verified native kinds | Text/symbol kinds only |
| Distinct native Initial marker | Unsupported | Stored initial comments supported |

Refer to [the original integration guide](https://github.com/forceply/plybyte/blob/8fe90c15703e22491286c255ab7322c3ec4b6b6a/docs/coordinated-annotation-candidate.md)
for source-specific limitations and previous corpus qualification.
The standalone change does not modify Board96, moves2 or a physical
database format. The new crate identity requires coordinated dependency
alignment; two different Cargo sources/versions of the same crate name
are not nominally identical.

## Standalone qualification receipt

[Initial ChessDB CI 47686876878](https://github.com/forceply/chessdb/actions/runs/47686876878)
passed all nine qualification jobs on source 0d1af8a. The native integration
job aligned both exact backend baselines to this single common crate and
registry GigaChess 0.4.0; native CBVault queries, PlyByte native preview and
paired plain annotation membership/attachment fixtures passed, including
the independent nominal type identity check. All six platform jobs, the
Rust 1.88 minimum-version test, rustdoc and external crate archive consumer
passed. Receipts are in evidence/qualification/47686876878.
The source-level extraction preserves semantics; the new Git/Cargo identity
has not yet been adopted in downstream authoritative branches.

## Historical 0.3 foundation qualification against GigaChess 0.5.0

The exact GigaChess 0.5.0 archive used for qualification has source
[251be247](https://github.com/itshak/gigachess-rs/commit/251be2479f586ce07c5610fd2e8c8f65f30ea809)
and SHA-256
5c203dc908a19451d351c1429373c31ba51517025138b068de6073cc17c7d9ed.

[Foundation archive qualification 48429584659](https://github.com/forceply/chessdb/actions/runs/48429584659)
passed all eight jobs at ChessDB 2879b2f, including installed archive
tests on six OS/architecture configurations and Rust 1.88. The upstream
archive was reproduced from exact source, not downloaded from crates.io.
This historical receipt predates the documentation corrections and does
not assert that either 0.5.0 or 0.3.0 is published. The corrected source
requires its own archive qualification. Final publication requires actual
registry identity. The native-driver migration to GigaChess 0.5 and ChessDB
0.3 remains separate; earlier downstream results are not evidence for
the migrated drivers.

## Pre-1.0 migration policy

The 0.1 release and historical evidence remain immutable. Version 0.2 is
a clean breaking consolidation. No prototype aliases, legacy cursor
decoder, duplicate query language or compatibility wrappers are retained
in the new API. See [migration-v02.md](migration-v02.md). Downstream
qualification must use the exact new consumer revisions, not the historical
0.1 harness. Do not infer final integration from standalone CI.

## Proposed final GigaChess 0.5.1 dependency

The next 0.3 foundation candidate uses GigaChess 0.5.1, exact source
76dab009047e4e852b204f230fa4eb25ac49e82c, archive SHA-256
22c969da2e614fc4d78290ac210ccd406aa9c7d739896bdca9e9d16819118c5c.

The GigaChess package job in
https://github.com/itshak/gigachess-rs/actions/runs/48728414906
has verified that exact package. Its performance qualification and actual
registry publication are separate gates. The new ChessDB archives must
pass their own staged qualification and the published prerequisite must
match the approved bytes before the foundation is released.

Earlier 0.5.0-linked receipts are historical and remain valid for their
exact source. Native driver adoption still requires coherent source,
dependency identity, correctness and performance qualification.
