## ADDED Requirements

### Requirement: Independent fragment implementation

The implementation SHALL satisfy the following scenario.

#### Scenario: Independent fragment implementation

- **GIVEN** a driver uses a different private index
- **WHEN** it implements portable fragment lookup
- **THEN** result IDs, ordering and witnesses agree with canonical replay without exporting a numeric native lane contract

### Requirement: Bounded ordered conversion

The implementation SHALL satisfy the following scenario.

#### Scenario: Bounded ordered conversion

- **GIVEN** a slow or cancelling sink requests small batches
- **WHEN** the driver converts records with several workers
- **THEN** range bookkeeping is bounded by live work and checked arithmetic handles the final partial batch without losing or duplicating records
