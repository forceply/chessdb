# Provisional consumer / driver / implementation surface map

This is the historical surface map at 9fbcb168, supplemented by the implemented metadata model in [metadata-ownership.md](metadata-ownership.md). The latter supersedes points 2–4 below. It records the coordinated
native pins in review-candidate-evidence.md. It is not a claim that every
compiler item has received final semantic disposition. Rustdoc JSON receipts
are authoritative for reachability, not intended stability. The current
crate version 0.2.1 is an unpublished integration version; the requested
breaking release is 0.3.0. Coordinate all manifest/lock changes and qualify
the registry-only graph after the architectural decision. Do not publish 0.2.1.

| Surface | Intended ownership | Rationale and concrete callers |
| --- | --- | --- |
| GameId, Snapshot, DriverDescriptor, IdentityLifetime, Consistency, ClassifiedError | portable core | scoped read; source-local IDs, not physical slots; CBVault mapped external source vs PlyByte pinned transaction |
| ReadDatabase, ReadSession, DatabaseDriver | portable core | GAT/session prevents transaction escape; typed source/options; no filesystem, async or Send/Sync requirement; examples/minimal_driver.rs proves count-free independent store |
| PageRequest, Page, Cursor, Sort, Eligibility, RecordKind, RecordState, StateSelection, Fact | portable core/query semantics | native ordered pagination and cursor binding; tests/independent_driver.rs sparse ID and lifecycle cases |
| HeaderReader, header::Visitor, header::Value/Projection/Origin | optional selected header profile | indexed-only requests, borrowed metadata; CBVault/PlyByte native projected headers; no full body materialization |
| BorrowedRecords, BorrowedVariations, VariationLine, BorrowedAnnotations | optional driver-native fast paths | associated views/scratch deliberately native; direct mapped or decoded moves2; not mandatory for owned logical reads |
| QueryPages, QueryWitnesses, SearchCount, QuerySession | optional independent profiles + composite bound | consumers need not request witnesses/count when paging; fail closed on complete query tree |
| OpeningStatistics, OpeningRows, OpeningCount, OpeningExplorer | optional exact game-derived profiles | preserve independent operations and count-free navigation; CTG/Polyglot books are not database member lists |
| RecordStream, ReadRecord, RecordCatalogue, KindCounts, ProjectionCoverage | optional streaming + portable receipt | native bounded transfer; inventories distinguish kind from lifecycle; callback errors currently common record::Error, typed sink error evolution requires review |
| DurableBatchWriter, IdempotentBatchWriter, Mutation, CommitReceipt, ImportReport/Failure | optional writer profiles | native committed prefix and idempotency, no mandatory transaction framework; require actual durable failure semantics |
| Profile, SupportedProfile, extension::Version/SchemaId/Descriptor/Extension/QueryPredicate/Predicate/invoke | discoverable optional contracts | scoped version negotiation and canonical predicate bytes; no per-record dynamic callback; external predicate test |
| Query, Expr, BoardAtom, RecordAtom, MetadataAtom, ExactPosition, Window, Persistence, VariationScope, Witness, MaterialCondition, event sequence types, annotation::Predicate | semantic consumer vocabulary | shared exact meanings; GigaChess owns all chess rules; backend owns plan and indexes |
| MetadataView, Capabilities, SortKey, PageRequest::finish_ordered, ReplayPlan/ReplayState, CompiledMetadata/Board, MaterialExistence, MoveLabels, PageCollector, ExplorerCollector/Output/Page, annotation::Demand/Compiled/Scan | driver SPI | reusable execution pieces, not mandatory execution pipeline; direct native seek and specialized index paths remain legal |
| matcher, text, parse helpers | shared semantic/SPIs, individual items need review | retain one semantics implementation, avoid making incidental helper signatures permanent |
| conformance::check_read/check_opening and Golden types | independent test kit | test-only callers, never invoked in hot production paths |
| CTG/Polyglot books, archives, LMDB maintenance, raw format decoding, acceleration sidecars | driver-specific | no forced common operation; explicit typed extensions only when useful; separate future book domain |
| record::* logical model and provenance | portable logical content plus unresolved legacy storage-boundary issue | native exchange in CBVault logical.rs, PlyByte unified_api.rs, PlyBridge conversion/src/lib.rs; see below |

## Actual residual metadata overlap and proposed review decision

1. Score is the canonical six-way result, including BothLost and Unknown.
   record::GameResult is a five-way PGN/legacy stored projection, not a second
   truth source. RecordAttributes::validate_playable currently accepts BothLost
   only with Unknown legacy result. Do not silently map BothLost to a draw or
   unfinished. Move the legacy representation behind explicit codec/storage
   mapping rather than change persisted enum ordinals. Review must decide the
   final portable Header result field; migration and read/write parity remain open.
2. metadata::PartialDate is a validated known year with optional components;
   record::PartialDate can encode entirely absent or contradictory components
   in existing stored records. query::date_fact maps all absent to Missing,
   contradictory to Undecodable, known valid to Value. PlyByte
   NativeHeaderView::date uses that function. A final portable type should
   have explicit missing/invalid semantics; keep physical stored date encoding
   until a tested projection is in place. Do not conflate a query bound with
   absence of the source date.
3. RecordAttributes currently contains native_result_code, native_eco_code,
   time_control_flags, source_record and source_game_id. CBVault logical.rs
   fills these from native metadata. PlyByte unified_api.rs uses
   native_result_code to distinguish missing from undecodable scores and
   time_control_flags for stored_time_controls; advanced/records.rs uses flags
   in its research header matcher. PlyBridge conversion/src/lib.rs explicitly
   inventories each for PGN projection loss. These are real callers, not unused
   fields. The final universal logical contract should expose semantic facts
   independently of source encoding, with typed/versioned provenance carrying
   raw values and source identity; native persistent codecs must roundtrip old
   fields without loss. The exact portable type and storage mapping are NOT
   implemented on this pin. Raw fields cannot simply be deleted or interpreted
   as a universal flag layout. A change to those signatures requires coordinated
   downstream migration and requalification.
4. RecordFacts duplicates owned header/fact projection used by PlyByte research
   paths (advanced/records.rs, unified_api.rs). It is not a second canonical
   consumer query model. Candidate direction: migrate remaining research paths
   to portable facts/borrowed views or move owned research projection into
   PlyByte; measure allocations and preserve behavior. Do not force cloning
   on the optimized path.
5. CoverageSummary::NativeSource carries detailed CBVault-derived counters.
   Distinguish complete stored inventory from complete source inventory;
   portable coverage needs explicit count units, omitted content, attachment
   resolution, and metadata completeness. Keep backend-specific details in the
   associated receipt. Reviewer must decide whether the present fields are
   generally meaningful or should be normalized into a smaller taxonomy.
6. record::Cancel owns the scoped token/deadline; query::Cancellation borrows a
   caller predicate for optimized execution. They are intentionally different
   ownership levels, but must use the same cancellation semantics. No per-ply
   allocation or mandatory Arc conversion. QueryError and record::Error share
   ClassifiedError categories but native diagnostics remain distinct.

## Review gate status

This map captures actual public profiles and known residual overlap, not a
complete item/caller-by-item semantic audit. The compiler baseline and final
source receipt exist, and source-level native function reconciliation exists;
finish individual ownership and portability decisions before declaring the
public API coherent/frozen. The review can challenge the proposed boundaries
and require alternatives; do not use this map to assert all items stable.
