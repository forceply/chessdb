## ADDED Requirements

### Requirement: Compatible native search extensions
New search capabilities SHALL preserve existing query constructors,
public signatures, result semantics and cursor encodings.

#### Scenario: Existing consumer
- **WHEN** a compatible common revision adds a search predicate
- **THEN** an existing valid query SHALL continue to compile and return the same logical result

#### Scenario: Unsupported predicate
- **WHEN** a reader does not support a new predicate
- **THEN** validation SHALL reject it before executing records

#### Scenario: Shared semantic addition
- **WHEN** a proposed page requires a new typed capability
- **THEN** both native adapters SHALL qualify the same contract and exact dependency identity before coordinated adoption
