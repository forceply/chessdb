## ADDED Requirements

### Requirement: Measured Material boxes

The library SHALL answer every box of the Material condition with one rule for
both colours, as defined by the `material` module documentation.

#### Scenario: Locked pawns only

- **GIVEN** White pawns on d4 and h2 and a black pawn on d5
- **WHEN** Blocked is searched
- **THEN** the position SHALL match, because Black has locked pawns only
- **AND** Not blocked SHALL NOT match

#### Scenario: Neither blocked nor open

- **GIVEN** one locked pawn and one other pawn on each side
- **WHEN** Blocked or Not blocked is searched
- **THEN** neither SHALL match

#### Scenario: Tablebase size

- **WHEN** Tablebases is searched
- **THEN** positions with seven men or fewer, kings and pawns included, SHALL match

#### Scenario: Connected describes the whole side

- **GIVEN** pawns on a2, b2 and h2
- **WHEN** Connected is searched for that side
- **THEN** the position SHALL NOT match, and its negated form SHALL match

#### Scenario: Colours are treated alike

- **WHEN** a position is mirrored vertically with the colours exchanged
- **THEN** each box SHALL give the mirrored position the same answer

#### Scenario: Pruning stays conservative

- **WHEN** a position matches a Material condition
- **THEN** its exact bounds SHALL NOT reject it
