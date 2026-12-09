## ADDED Requirements

### Requirement: Supported canonical text survives

The implementation SHALL satisfy the following scenario.

#### Scenario: Supported canonical text survives

- **GIVEN** a logical record supplies a nonempty source and annotator and the writer accepts the record
- **WHEN** the same-format reader reopens the written record
- **THEN** typed values match the input or the operation explicitly declares and reports that loss before it is accepted

### Requirement: No false absence

The implementation SHALL satisfy the following scenario.

#### Scenario: No false absence

- **GIVEN** a native projection cannot establish a requested text fact
- **WHEN** an owned logical consumer evaluates Missing or its negation
- **THEN** unsupported or undecodable evidence cannot silently become a definite missing fact

### Requirement: Faithful repeated conversion

The implementation SHALL satisfy the following scenario.

#### Scenario: Faithful repeated conversion

- **GIVEN** a recognized field has a canonical value and retained raw evidence
- **WHEN** the record is written and reopened a second time
- **THEN** the original fact is recoverable, duplicate-tag policy is deterministic and provenance/coverage identifies any transformation
