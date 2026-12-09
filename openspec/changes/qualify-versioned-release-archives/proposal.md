# Qualify versioned release archives

## Why
Independent review findings F02, F07 and F08 establish dependency isolation,
package provenance and breaking-version publication blockers. Current 0.2.1
development manifests do not authorize a compatible patch release.

## What changes
Stage the breaking ChessDB 0.3.0 family and optional-parallel GigaChess 0.4.2,
qualify the actual distributable archives and exact supported native packages
through a temporary registry or already accepted published dependencies.

## Impact
No new runtime abstraction. No compatibility alias. No release or tag until
owner approval. The private ScidVault driver is not implicitly publishable.
