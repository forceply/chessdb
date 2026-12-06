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
