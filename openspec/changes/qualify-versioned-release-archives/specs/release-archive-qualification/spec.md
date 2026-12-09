## ADDED Requirements

### Requirement: Breaking contract package identity
A breaking pre-1.0 public API MUST use a new minor version rather than a compatible patch release.

#### Scenario: Independent installation
- **WHEN** an independent consumer installs the new approved contract family
- **THEN** its resolved common nominal type identity and supported feature graph MUST match the qualified archive receipt.

### Requirement: Actual staged package qualification
Each intended publication MUST be qualified from the actual distributable archive, without unpublished workspace sources substituting for package contents.

#### Scenario: Contract-only installation
- **WHEN** a fresh consumer installs the default-free common contract
- **THEN** its normal and build dependency graph MUST exclude Rayon, Crossbeam, chessdb-exec and chessdb-conformance.

#### Scenario: Selected native installation
- **WHEN** a consumer installs a selected native driver
- **THEN** all required native packages and public entry points MUST be present and independently qualified on supported targets.

### Requirement: Publication authorization
Successful staging MUST NOT publish packages or create release tags without separate owner authorization.

#### Scenario: Unresolved gate
- **WHEN** an exact candidate has unresolved correctness, performance, archive or independent review findings
- **THEN** publication MUST remain blocked.
