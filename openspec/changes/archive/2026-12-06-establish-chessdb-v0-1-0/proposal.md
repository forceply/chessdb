## Why

The shared query foundation is qualified in two native database engines but
lives inside PlyByte as an unpublished research crate. An independent home
and one public package identity are necessary before coordinated releases.

## What Changes

- Extract the qualified implementation with its relevant history and MIT notices.
- Establish the independent ChessDB 0.1.0 crate on published GigaChess 0.4.0.
- Document supported semantics, capability boundaries, provenance and
  downstream integration.
- Initialize OpenSpec and six-platform CI, independent package and consumer
  qualification, and a gated version-tag publication workflow.
- Preserve current downstream source pins until separately qualified adoption.

## Capabilities

### New Capabilities

- `standalone-query-foundation`: independent common crate and interoperability.
- `qualified-release`: reproducible package validation and tag-only publishing.

### Modified Capabilities

None. Existing query semantics are preserved.

## Impact

New public repository and crate; future CBVault/PlyByte dependency alignment.
No physical database migration, feature expansion or backend publication.
