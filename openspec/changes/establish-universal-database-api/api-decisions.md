# Operation and ownership decisions

| Current function family | Decision | Canonical direction / reason |
|---|---|---|
| CBVault Database::open/open_with_mode, PlyByte create/open/open_read_only | common open/read profile; create optional write; typed native options | do not conflate source resolution with LMDB creation |
| CBVault NativeQuerySession::new; PlyByte Database::read, snapshot_id, ReadSnapshot::id | shared session acquisition and snapshot identity | retain scoped LMDB read transaction and CBVault immutable source |
| CBVault records/game_count; PlyByte count | separate physical catalogue vs eligible exact count | record kinds, deleted and guiding text not live games |
| header_ref/header/headers/visit_headers/record_batch | canonical single/batch/visitor + borrowed SPI | preserve lazy header-only reads and bounded ordering |
| CBVault game/game_with/GameBuf; PlyByte mainline/game/record | logical read with mandatory coverage plus borrowed access | no materialization for hot queries; caller-selective data |
| visit_record_lines/visit_variations | shared complete record line/board view, variation paths, cancellable | preserve no duplicate mainline replay and borrowed words |
| metadata/guiding_text/entity_source/name/find | common logical metadata/optional nonplayable and entity lookup | raw namebase IDs, offsets and wire structures stay native |
| visit_annotation_facts/resolve_annotation_move/visit_resolved_annotation_facts | raw native extension; portable evidence + resolution semantics common | don't erase native provenance or equate incomplete absence |
| visit_annotations/visit_shared_annotations/visit_resolved_annotations | unify projected borrowed annotations, demand and inventory | versioned opaque native extension |
| page/shared_query_page/page_measured/shared_query_page_measured | one page and measured diagnostics | native execution, count-free pagination, no legacy alias |
| count/shared_query_count | canonical exact count | no ranked rows or witnesses allocated |
| search_ids/search_range/scan/scan_range/scan_ids/scan_id_page | common query/stream or partition capability; native-only scan internals | retire duplicate public filter/query semantics after parity, don't remove optimized scanner |
| opening_page/statistics/count/rows and shared_ variants | common four operations | independent stats/count/rows; retain combined native optimization |
| record_witnesses/shared_record_witnesses | common evidence | exact branch coordinates, occurrence identity and projections |
| for_each_game/for_each_range/convert_parallel/visit | common streaming with selection, demand, completion, progress and optional partition | native ordered parallel algorithms and reusable scratch |
| game_pgn/game_pgn_with*/export_span*/export_pgn/read_pgn/write_pgn | common exchange contract and portable codec; native optimized exporters retained as qualified implementations | PGN only when requested; no duplicate parser semantics |
| read_playable_record/playable_record/stream_playable_records/import_chessbase* | shared record read/stream/write, explicit projection receipts; native reader in CBVault | PlyByte should not own ChessBase interpretation |
| commit/commit_idempotent/import_batches*/import_records*/import_pgn* | optional write, batch/import and idempotency capabilities | expected snapshot and durable prefix semantics |
| verify | common logical verification; optional native structural inspection | no false equivalence of checks |
| indexes/set_indexes/rebuild_indexes/configure_opening_cache/update_opening_cache_selection | PlyByte maintenance extension | physical optimization not universal |
| reclaim_dictionary/compact_copy/prepare_indexed_copy/allocated_bytes/table_bytes/runtime_version | PlyByte-specific extension/diagnostics | do not impose LMDB semantics on other drivers |
| generation_of/stem_of/members/optional/read_mode/header_source/offset_of/wide/flags/cbj | CBVault-specific extension and discovery adapter | raw physical metadata remains backend-specific |
| CTG Book/ScanBook/NativeBook probe/verify/tree/stats/stream | separate opening-book profile considered after conformance; keep current CTG operations native | book is not game DB and cannot invent game IDs, occurrence or database statistics |
| CBV/CBZ archives and extraction | format-specific source preparation, future optional archive profile | not mandatory game database operation; explicit safety/fidelity |
| PlyByte research fragment/pattern/page/aggregate/explain/replay_control/root_profile | internal research/oracle or typed canonical equivalent | remove competing public vocabulary, retain benchmark paths |
| ChessDB matcher/material/query/annotation/events/text helpers | shared driver SPI if reusable; stable consumer vocabulary separate | no forced generic evaluator; preserve specialized plans |
| cbvault-format/cbvault-chess physical primitives; plybyte-index/codec/mmap/runtime guards | native internals or backend-specific expert API | chess rules belong to GigaChess, format encoding stays driver-specific |
| Duplicate Score/TimeControl/Ending/PartialDate/TextMatch/Error/Cancel | unify semantics after exact mapping audit, not by blind type alias | preserve unknowns, BothLost, partial dates, deadlines, native error cause |
| Other public constructors/accessors | see function-inventory.tsv | source-level rows classify each lexical public function; verify reachability and trait/re-export coverage with compiler tooling |

## Shared code migration discipline
For each symbol record qualified source, signature, visibility/features, application callers, semantic equivalence, allocation/replay/copy cost, ownership and destination. Only move code that actually has identical semantics. Compare direct native and standardized path for identical operation and demand; preserve low-level expert escape hatches when not interchangeable. No two consumer-visible ways of expressing same query. Third-party driver must be able to implement just minimal read profile with non-PlyByte schema and alternate ID numbering; optional search and write must not force stub panics.
