# Shared target pressure

## ADDED Requirements

### Requirement: Canonical target pressure

A typed board atom SHALL test a named non-king target's own-side defenders and opponent attackers on the same board and target, using an explicit geometric mode and force-count mode.

#### Scenario: Geometric pinned attacker
- **WHEN** a geometrically aiming piece is pinned
- **THEN** it counts once regardless of legal capture or side to move

#### Scenario: Transparent battery
- **WHEN** a qualifying aiming pawn, rook, bishop or queen of either color lies in front of a compatible slider on a ray
- **THEN** transparent-battery pressure counts both distinct origins, while ordinary direct pressure does not count the hidden slider

#### Scenario: Empty destination and promotion
- **WHEN** a pawn attacks an empty en-passant destination or can capture with multiple promotion choices
- **THEN** an empty target never matches and the pawn counts once, not once per legal promotion choice

#### Scenario: Exact force and invalid request
- **WHEN** a force specifies named role counts and additional arbitrary men
- **THEN** minimum or exact mode applies to distinct origin counts, and a target king, both forces empty or force above sixteen is refused before data access

### Requirement: Whole-record and bounded search

Position search SHALL use checked u32-inclusive move-window bounds without truncating historic positions or silently changing previous valid smaller bounds.

#### Scenario: Whole record
- **WHEN** a caller requests whole-record existence
- **THEN** relative numbering and a full u32 bound include start and final positions without a u16 cutoff; the backend must explicitly admit wide-window execution

#### Scenario: Unsupported capability
- **WHEN** a reader cannot execute pressure or a requested wide window
- **THEN** capability validation refuses the atom or window before record I/O, even under negation, unreachable Boolean branches and empty databases

#### Scenario: Cursor binding
- **WHEN** a pressure parameter or move-window scope changes
- **THEN** a prior cursor cannot bind to the different exact query; obsolete wire versions are refused

### Requirement: Shared replay and ownership

The shared executor SHALL implement exact borrowed board-level pressure, integrated with existing Boolean, scope and witness semantics, without introducing a driver-specific database scan or unsound impossibility certificate.

#### Scenario: Distinct positions or targets
- **WHEN** record-level independent existentials or a simultaneous board expression are evaluated
- **THEN** they preserve their existing different meanings and pressure never combines attackers on one man with defenders of a different man
