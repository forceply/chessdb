## ADDED Requirements

### Requirement: Bounded evidence-led release closure
The coordinated release SHALL preserve demonstrated gains and complete at most two focused remediation rounds before returning unresolved performance-only issues for explicit owner disposition. Existing qualification gates SHALL remain unchanged.

#### Scenario: Performance-only finding remains
- **WHEN** a paired workload remains adverse or inconclusive after bounded remediation
- **THEN** the release ledger SHALL record exact identities, raw results, impact, bounds, cause, mitigation and follow-up
- **AND** an independent reviewer and owner SHALL explicitly approve any release-specific exception before publication.

#### Scenario: Mandatory correctness finding remains
- **WHEN** a correctness, fidelity, durability, provenance, compatibility or packaging gate fails
- **THEN** the affected release SHALL remain blocked
- **AND** the failure SHALL NOT be waived as a performance limitation.

### Requirement: Registry-only coordinated release
The release SHALL use a single published foundation identity and a complete dependency-ordered archive inventory including CBVault CLI.

#### Scenario: Exact candidate rehearsal
- **WHEN** candidate archives are staged for final review
- **THEN** all 14 new archives SHALL be verified by checksum, registry-only external consumer and applicable tests
- **AND** no production source override or nonpublish fixture dependency SHALL remain.

#### Scenario: Authorized publication
- **WHEN** independent approval and explicit owner authorization identify exact qualified artifacts
- **THEN** publication SHALL follow the verified dependency order and registry integrity checks
- **AND** a failure SHALL stop dependent publication and preserve its evidence.

### Requirement: Stable contribution boundary
The unified CBVault release SHALL expose a documented, frozen public API and behavior contract with contribution checks that prevent unintended breaks.

#### Scenario: Routine contributor change
- **WHEN** a contributor submits a change against the accepted 0.6 baseline
- **THEN** API compatibility, semantic and relevant performance gates SHALL verify the change
- **AND** a breaking change SHALL require a separate owner-approved minor-release proposal.
