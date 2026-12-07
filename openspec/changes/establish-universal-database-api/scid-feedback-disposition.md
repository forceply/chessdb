# Independent SCID feedback — disposition ledger

Input: owner-provided preliminary SCID report, reviewed common revision
48f841c61838ff7864d990983ac5ed2ef1c57a44.
This ledger distinguishes agreement with a finding from verified closure.
Do not freeze the API or send a final review assignment on the strength of
this preliminary report alone. No SCID driver or third-party code reuse is authorized.

| ID | Disposition | Current evidence and closure requirement |
|---|---|---|
| F01 | Accept; implemented candidate, qualification open | RecordState independent of RecordKind; removed legacy Inactive kind; lifecycle read selection and cursor binding; active/marked-deleted/inactive/unknown-state catalogue with kind counts. Independent fixture retains marked-deleted body; native catalogue and PlyBridge migrated. Native deleted-body and restoration not advertised. Native legacy discriminants 0–3 retained; verify all persisted formats and loss policy. |
| F02 | Accept; implemented | IdentityLifetime defaults to Snapshot. Driver-specific lineage claims require compaction/replacement evidence. |
| F03 | Accept; implemented, allocation gate open | HeaderReader selected-field visitor, field origins, bounded ordered batches, duplicate IDs and unsupported-field tests. CBVault and PlyByte implement. PlyByte full text header path still constructs owned strings internally; no zero-copy claim. |
| F04 | Accept; implemented | Validated ordered page construction, native continuation boundary and independent sparse-key fixture. Drivers retain sorting and membership responsibility; extend independent non-ID and exact-total qualification. |
| F05 | Accept; implemented | QueryPages and QueryWitnesses separate; QuerySession blanket composite; native consumers migrated. |
| F06 | Accept; partially qualified | Retained exact legal EP and castling rights; added equal-placement different-rights case and 513-ply collector case. Actual long-game traversal and independent SCID codec evidence remain open. |
| F07 | Accept; implemented | OpeningStatistics/OpeningRows/OpeningCount and composite OpeningExplorer, native consumers migrated; historical paired explorer parity obtained. |
| F08 | Accept; partial | Canonical Score and semantic TimeControls; native flag mapping moved to drivers. Legacy raw attributes, PGN GameResult/date distinctions and portable provenance ownership still require audit; no physical rewrite. |
| F09 | Defer pending evidence | Owned stream retained; measure borrowed logical exchange before standardizing. |
| F10 | Defer pending evidence | Contiguous decoded variation line retained; forward state-dependent codec visitor not required of drivers. |
| F11 | Accept; implemented | Shared ReadSession error classification and separate query/witness profiles, composed cancellation. |
| F12 | Accept; implemented | Count-free browse minimum; optional supports_browse_count, updated conformance. |
| F13 | Accept; partial | Typed DatabaseDriver factory contract and application-owned operation-boundary enum dispatch. Native factory discovery adoption not complete. |
| F14 | Accept documentation | Portable limits distinct from native storage limits; no silent truncation. |
| F15 | Accept; partial | Orthogonal inventory counters and driver-specific coverage retained; universal coverage taxonomy still needs source-neutral audit. |

## Independent ecosystem findings

Brett is a reported MIT Rust SCID3/4 implementation at
61cf21fa7f9a05f7031df5287e20b04741d9a7be, already consuming CBVault Format.
Potential collaboration only, conditional on source provenance and license review.
No code has been imported. SCID5, other implementations, foreign-language bridges,
ChessBook and repertoire remain outside this change. Reported reference test
results and third-party performance figures are not ChessDB qualification.

## Gate

The major lifecycle, header, pagination and split-profile changes are now
implemented on a coordinated candidate, not merely proposals. Review readiness
remains conditional on the missing ownership/SPI audit, source-neutral metadata
and coverage decisions, application evidence and performance closure. See
review-candidate-evidence.md for exact revisions and outstanding gates.
