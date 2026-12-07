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
