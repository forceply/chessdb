# Independent SCID feedback — disposition ledger

Input: owner-provided preliminary SCID report, reviewed common revision
48f841c61838ff7864d990983ac5ed2ef1c57a44.
This ledger distinguishes agreement with a finding from verified closure.
Do not freeze the API or send a final review assignment on the strength of
this preliminary report alone. No SCID driver or third-party code reuse is authorized.

| ID | Disposition | Current evidence and closure requirement |
|---|---|---|
| F01 | Accept, critical, OPEN | lifecycle.rs prototypes independent RecordState and RecordIdentityInspection. This is not a complete fix: RecordKind::Inactive, PlayableRecord attributes, eligibility, cursor binding, catalogue and exchange still need coherent migration. Preserve physical discriminants/bytes with driver-owned codec types; no silent active/deleted conversion. Require deleted playable fixture, restoration semantics where supported, and inactive/unknown distinctions. |
| F02 | Accept, implemented common contract | IdentityLifetime defaults to Snapshot, distinct from consistency. Require driver-specific evidence before advertising SourceLineage, including compaction/replacement. |
| F03 | Accept, OPEN | Portable selected-field borrowed header contract and bounded ordered batch visitor; no full record or forced string allocation. Evaluate MetadataView as basis, distinguish indexed versus body-derived facts. |
| F04 | Accept, implemented provisional contract | PageRequest limit/count-only/validated_boundary/finish_ordered; SortKey::id; independent sparse ordered-page fixture. Driver must establish correct sort key and exact membership; shared code validates boundary and page shape. Native paths need tests for non-ID ordering, duplicate IDs and exact totals. |
| F05 | Accept, OPEN | Split query pages and witness retrieval into independent static traits; migrate downstream call sites and reconcile classified errors. |
| F06 | Accept, preserve existing exact semantics, OPEN tests | Native SCID placement/turn matches may only be candidates; verify rights, legal EP, variant and full ply width. Add independent long-ply fixture and placement-equal rights/EP negatives. Do not weaken existing semantics. |
| F07 | Accept, implemented provisional contract | OpeningStatistics, OpeningRows, OpeningCount, blanket composite OpeningExplorer. Both existing native implementations migrated without replacing native execution. Qualification pending. |
| F08 | Accept, OPEN | Audit Score/date distinctions and portable/native metadata ownership, including time-control flags and format-specific codes; provenance must survive direct conversion or be reported as a loss. No generic source-specific bag on hot header paths. |
| F09 | Defer borrowed logical exchange until evidence | Owned logical stream remains supported. Measure allocation/replay cost before adding optional borrowed exchange. |
| F10 | Defer forward state-dependent codec visitor pending evidence | Retain contiguous decoded VariationLine for its existing consumers; future forward visitor need not force a second decode or replay. |
| F11 | Accept, OPEN | Reconcile classification with split query profiles. |
| F12 | Accept, OPEN | Count-free browse should be minimal; exact counting must be discoverable and conformance should not require it of all sources. |
| F13 | Accept, partially implemented | Application-owned enum dispatch with real CBVault/PlyByte consumer; common source factory/discovery conventions remain open. No mandatory path or plugin ABI. |
| F14 | Accept documentation | Portable limits are not native storage limits; document extension/negotiation rather than silently truncate. |
| F15 | Accept, OPEN with F08 | Portable coverage categories and native detailed receipts remain distinct; audit universal summary fields for source-specific assumptions. |

## Independent ecosystem findings

Brett is a reported MIT Rust SCID3/4 implementation at
61cf21fa7f9a05f7031df5287e20b04741d9a7be, already consuming CBVault Format.
Potential collaboration only, conditional on source provenance and license review.
No code has been imported. SCID5, other implementations, foreign-language bridges,
ChessBook and repertoire remain outside this change. Reported reference test
results and third-party performance figures are not ChessDB qualification.

## Gate

F01, F03, F05, F08, F11 and F12 remain substantive pre-review work.
F06 requires additional golden cases. Native qualification and paired performance
evidence remain mandatory. The current candidate is deliberately not frozen.
