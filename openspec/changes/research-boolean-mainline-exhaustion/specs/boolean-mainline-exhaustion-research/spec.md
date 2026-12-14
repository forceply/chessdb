## ADDED Requirements

### Requirement: Evidence-gated Boolean replay optimization
Any optional shared replay optimization SHALL preserve canonical query truth, ordered IDs, evidence, errors and completeness, without imposing a storage implementation or unqualified performance loss.

#### Scenario: Restricted membership expression is settled
- **WHEN** a supported pure mainline ID-only Boolean shape has a definitive answer and skipping remaining replay is semantically valid
- **THEN** the experimental implementation may stop earlier with exactly the same observable result

#### Scenario: Unsupported shape or validation obligation
- **WHEN** witness delivery, additional branches, terminal requirements, unknown predicate semantics or validation obligations prevent the proof
- **THEN** retain existing replay behavior

#### Scenario: Incomplete qualification
- **WHEN** semantic and paired performance evidence is incomplete or adverse
- **THEN** retain the approved release and keep the experiment isolated
