## ADDED Requirements

### Requirement: Independent public driver contract
ChessDB SHALL define a lightweight open native API without dependency on concrete drivers, preserving one canonical logical and query type identity.
#### Scenario: Independent driver and generic application
- **WHEN** a separately authored minimal driver and CBVault and PlyByte implement the read profile
- **THEN** the same generic consumer SHALL open a session, obtain capabilities and read records without backend-specific query translation
- **AND** optional profiles SHALL NOT require unsupported stub implementations.

### Requirement: Native specialization and bounded access
The core SHALL allow borrowed views, reusable scratch, bounded streaming, native indexing and native session lifetimes.
#### Scenario: Native hot path
- **WHEN** a header-only or borrowed moves2 operation runs through the shared contract
- **THEN** it SHALL NOT introduce extra owned record construction, text serialization, per-record dynamic dispatch or redundant decoding/replay
- **AND** existing storage and execution optimizations SHALL remain available.

### Requirement: Exact query and coverage semantics
All supported shared operations SHALL retain canonical search, sorting, cursor, witness, metadata, inventory and projection semantics.
#### Scenario: Unsupported extension or inventory under negation
- **WHEN** a query requires unsupported inventory or an unknown required extension even in an unreachable branch
- **THEN** the driver SHALL reject it before accessing records
- **AND** missing, unknown, corrupt and unsupported SHALL remain distinguishable.
#### Scenario: Native logical conversion
- **WHEN** a CBH or 2CBH record is transferred to a writer
- **THEN** the direct typed record and explicit coverage SHALL be used without intermediate PGN
- **AND** record/source identity and omissions SHALL be accounted for.

### Requirement: Extensible capability profiles
The API SHALL support versioned typed optional profiles and driver-specific extensions without modifying core required traits.
#### Scenario: Third-party extension
- **WHEN** a driver advertises a namespaced versioned operation or predicate
- **THEN** a compatible consumer SHALL discover and use it through the optional extension boundary
- **AND** unrecognized required versions SHALL be rejected rather than silently ignored
- **AND** native clients SHALL incur no mandatory runtime host overhead.

### Requirement: Read consistency and optional writes
The API SHALL expose actual session consistency and independently qualified mutation/durability capabilities.
#### Scenario: Read-only or transactional driver
- **WHEN** a read-only source is asked to write or a transaction has a stale expected snapshot
- **THEN** the request SHALL fail before unauthorized mutation
- **AND** bulk failure SHALL report only the actually committed prefix.

### Requirement: Performance preservation
No native operation SHALL degrade due to API consolidation.
#### Scenario: Paired qualification
- **WHEN** baseline, candidate concrete and generic paths are compared on identical semantics and controlled workloads
- **THEN** all required result hashes and resource/structural gates SHALL pass
- **AND** any reproducible regression or inconclusive required comparison SHALL block acceptance.

### Requirement: Stable evolution and publication boundary
Core and optional driver contracts SHALL have documented compatibility rules, independent conformance, exact dependency identities and a coordinated release boundary.
#### Scenario: Additive capability
- **WHEN** a new optional feature is introduced after the new contract is established
- **THEN** an existing independent conforming driver SHALL still compile and retain its previous capabilities
- **AND** no release SHALL be published without explicit owner approval.

### Requirement: Orthogonal minimal session contracts

An implementation SHALL provide only the capabilities it supports, without
requiring owned logical record retrieval or browsing as a prerequisite
for aggregate, borrowed, header or query capabilities.

#### Scenario: Independent aggregate-only provider

- **WHEN** a source provides exact opening statistics without individual records
- **THEN** it can implement the minimal session and opening statistics profile
- **AND** it is not required to provide a synthetic record or unused browse operation.

### Requirement: Isolated portable core

ChessDB SHALL separate portable contracts from optional execution and
conformance packages. The core SHALL NOT depend on those packages or
require parallel execution dependencies.

#### Scenario: Lightweight independent consumer

- **WHEN** a consumer builds only the portable ChessDB contracts
- **THEN** it can compile without the reference execution package or conformance package
- **AND** no Rayon or Crossbeam normal dependency is introduced by GigaChess.

### Requirement: Native physical codec independence

A physical driver SHALL define stable versioned native bytes and mutation
hash domains independent of public ChessDB Rust struct field order and serde ordinals.

#### Scenario: Additional metadata evolution

- **WHEN** portable metadata evolves
- **THEN** a previously written native database is interpreted only according to its explicit physical format version
- **AND** ordinary indexed operations do not decode unrequested supplemental facts.

### Requirement: ForcePly repository ownership before publication

The new ChessDB release SHALL be published only from the transferred
forceply/chessdb repository after active dependency and repository references
have been reconciled.

#### Scenario: Release attempted from previous owner

- **WHEN** a version tag is pushed under itshak/chessdb
- **THEN** publication is not authorized by the release workflow.
