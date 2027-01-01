# Typed move sequence execution

## ADDED Requirements

### Requirement: Distinct attributed sequence moves

A qualified sequence capability SHALL evaluate typed constraints over actual checked move events along a single compatible branch with explicit ordered or unordered distinct moves and resource limits.

#### Scenario: Ordered branch witness
- **WHEN** a sequence matches on a descendant variation
- **THEN** each step refers to a true compatible move occurrence, never a replaced ancestor or sibling, with exact canonical labels and span

#### Scenario: Unsupported or unbounded shape
- **WHEN** a step, scope, witness projection, negative condition or resource budget is unsupported
- **THEN** validation refuses it before record access and never substitutes another search

#### Scenario: Demanded special move facts
- **WHEN** castling, promotion, en passant or check/mate criteria are requested
- **THEN** GigaChess event facts provide typed meaning, not display notation or stale caches
