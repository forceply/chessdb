# qualified-release Specification

## Purpose

Ensure that the public ChessDB crate is reproducibly qualified and published only from an owner-accepted, version-matching tag.

## Requirements

### Requirement: Verified public release

The crate SHALL have reproducible public qualification and version-tag-only
publication.

#### Scenario: Ordinary development

- **WHEN** a push, pull request or manual qualification run occurs without a release tag
- **THEN** no registry publication SHALL occur

#### Scenario: Accepted version tag

- **WHEN** an accepted v0.1.0 tag references main history and its manifest version matches
- **AND** platform, MSRV, docs, package and native consumer gates pass
- **THEN** the release job SHALL use the repository registry secret to publish the exact package
- **AND** it SHALL verify the registry checksum and fresh registry-only resolution

#### Scenario: Failed qualification

- **WHEN** a gate fails or a tag does not match the package version
- **THEN** publication SHALL not proceed
