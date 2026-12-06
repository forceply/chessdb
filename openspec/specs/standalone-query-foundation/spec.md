# standalone-query-foundation Specification

## Purpose

Establish one storage-independent, native Rust query and evidence contract with compatible nominal type identity across database backends.

## Requirements

### Requirement: Independent canonical query library

The library SHALL expose the qualified shared query and evidence contracts
without depending on either concrete native backend.

#### Scenario: One common nominal identity

- **WHEN** CBVault and PlyByte compile against the same ChessDB and GigaChess identities
- **THEN** a common Query SHALL be accepted by both without a second translation model
- **AND** the preserved native annotation fixture SHALL return equivalent results for explicitly preserved facts

#### Scenario: Native coverage mismatch

- **WHEN** a query requires NativeSource inventory on a StoredLogical reader
- **THEN** the reader SHALL reject the query before record execution

#### Scenario: Qualified extraction

- **WHEN** the independent source is compared with the original qualified shared source
- **THEN** runtime semantics SHALL remain unchanged and original attribution SHALL be retained
