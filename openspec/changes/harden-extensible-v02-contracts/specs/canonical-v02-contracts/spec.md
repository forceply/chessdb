## ADDED Requirements

### Requirement: Explicit native support
A reader SHALL validate requested record and board predicates, scope,
projection, fields and inventory before record execution.

#### Scenario: Unsupported hidden predicate
- **WHEN** a query contains an unsupported atom under negation or a short-circuited branch
- **THEN** preflight SHALL reject the query

### Requirement: Canonical move facts
Move-event evidence SHALL use the GigaChess move-event identity directly.

#### Scenario: Requested double check
- **WHEN** a move event requests double-check facts
- **THEN** the event SHALL carry the requested fact or an explicit unavailable fact

### Requirement: Versioned cursor binding
Cursor bindings SHALL be deterministic, bounded and source/snapshot/query bound.

#### Scenario: Obsolete cursor
- **WHEN** the reader receives a version 1 token
- **THEN** the reader SHALL reject it as an unsupported version

### Requirement: One native query vocabulary
The common crate SHALL expose one typed expression model and no obsolete
dialog query compatibility surface.

#### Scenario: Rating pair
- **WHEN** a query requests an exact mean or difference of two ratings
- **THEN** both required fields SHALL be validated before record access
- **AND** an unavailable rating SHALL remain unknown under negation

#### Scenario: Incomplete ECO subcode
- **WHEN** the base ECO code is known but the required subcode is not
- **THEN** a partially overlapping interval SHALL evaluate to Unknown

#### Scenario: Native identity and evidence
- **WHEN** a backend uses the common source-local game and snapshot identity
- **THEN** equivalent stored ID representations SHALL use the same nominal common type
- **AND** page and single-record witness capabilities SHALL be checked separately
