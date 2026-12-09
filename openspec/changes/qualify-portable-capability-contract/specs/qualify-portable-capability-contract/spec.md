## ADDED Requirements

### Requirement: Predicate-specific inventory

The implementation SHALL satisfy the following scenario.

#### Scenario: Predicate-specific inventory

- **GIVEN** a driver advertises general annotation support but declines one predicate for a requested inventory
- **WHEN** that leaf appears directly, under negation or in an unreachable Boolean branch
- **THEN** validation returns Unsupported before accessing a record, including on an empty database

### Requirement: Multiple qualified inventories

The implementation SHALL satisfy the following scenario.

#### Scenario: Multiple qualified inventories

- **GIVEN** a driver supports the exact requested predicate and non-default inventory
- **WHEN** the caller explicitly requests that inventory
- **THEN** validation accepts the declared combination and default-inventory behavior remains unchanged

### Requirement: Exact variation visitor failure

The implementation SHALL satisfy the following scenario.

#### Scenario: Exact variation visitor failure

- **GIVEN** a visitor returns a nonconvertible application error after the first delivered line
- **WHEN** each native variation reader invokes it
- **THEN** the original visitor error is returned once, delivery stops and a native decoding failure remains independently classifiable
