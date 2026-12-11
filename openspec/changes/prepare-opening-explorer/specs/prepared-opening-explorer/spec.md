## ADDED Requirements

### Requirement: Explicit optional prepared opening membership
A backend MAY advertise a separate prepared opening explorer capability. An advertised preparation SHALL establish exact first-mainline membership for the complete canonical selection and target at the current snapshot, using existing opening semantics; ordinary operations SHALL remain available without preparation or hidden preparation cost.

#### Scenario: Complete result reuse
- **GIVEN** a qualifying immutable snapshot and selected games with repeated, root, and terminal positions
- **WHEN** preparation succeeds and count, statistics and multiple pages are requested
- **THEN** exact count, continuation aggregates, first occurrence rows, rank and totals equal independent known answers and ordinary operations without repeated game-position traversal.

#### Scenario: Capability absent
- **GIVEN** a backend that does not advertise the optional prepared capability
- **WHEN** an application uses ordinary explorer operations
- **THEN** existing behavior, error and resource contracts remain unchanged.

### Requirement: Identity and cursor compatibility
Prepared results SHALL bind source, snapshot/generation, canonical sort-independent selection and exact target. Requests SHALL apply existing capability validation and cursor binding; no stale or partial result SHALL be returned.

#### Scenario: Sort changes and cursor interoperability
- **GIVEN** a prepared result and an ordinary cursor for the same snapshot, selection, target and sort
- **WHEN** either prepared or ordinary paging resumes the cursor or starts a different supported sort without that cursor
- **THEN** each page matches the canonical ordered result with the same exact denominator, and the mismatched-sort cursor is rejected.

#### Scenario: Stale or mismatched input
- **GIVEN** a result whose snapshot, source, target or selection differs from the requested operation
- **WHEN** it is reused
- **THEN** the backend rejects it without returning stale data or silently rebuilding.

### Requirement: Bounded atomic preparation and independent operations
Preparation SHALL observe explicit checked resource admission and cancellation, publish only a complete result, and preserve independent count, statistics and ranking error semantics. A failure SHALL discard provisional construction; a later valid request MAY retry.

#### Scenario: Resource exhaustion and cancellation
- **GIVEN** a selection exceeding retained/working budget or a cancelled operation
- **WHEN** preparation or a subsequent page/statistics request executes
- **THEN** a classified failure is returned, no partial result is usable, and no unbounded retained allocation or hidden retry occurs.

#### Scenario: Unrelated metadata fault
- **GIVEN** an otherwise valid matching game with an invalid score or sort field not required by selection
- **WHEN** membership count is requested through preparation
- **THEN** the count remains exact and unrelated field evaluation does not fail it
- **AND WHEN** a statistics or sort operation needs that invalid field
- **THEN** it reports the same classified error as the ordinary operation.

### Requirement: Measured opt-in qualification
Every advertised implementation SHALL demonstrate independent exact parity, bounded preparation and resource behavior, repeated-request performance including preparation and no unexplained regression for unprepared callers.

#### Scenario: Interactive workload
- **GIVEN** sparse and dense selections on 25K, 100K and 1M real corpora
- **WHEN** first and repeated count/statistics/ranked page workloads are compared on hosted paired runs
- **THEN** build/drop, memory, first-request latency, repeated latency and break-even are reported; no benefit is presumed from excluding preparation or comparing different semantics.
