# Releasing ChessDB

Publication is automatic only for an explicitly accepted version tag.
Ordinary pushes, pull requests and manual qualification runs never publish.

1. Keep the manifest version, lock, changelog, compatibility matrix and
   documentation aligned. Pass OpenSpec validation, all six platform jobs,
   MSRV, documentation, normalized archive consumer and native integration.
2. In GitHub repository **Settings → Secrets and variables → Actions**,
   add the repository secret named `CARGO_REGISTRY_TOKEN` with a
   crates.io API token authorized to publish the intended crate. Never
   put the token in source, chat, workflow inputs or logs.
3. After the owner accepts the exact qualified main revision, create and
   push its matching tag (for the first release: `v0.1.0`). Do not tag
   an unreviewed branch or a different manifest version.
4. Tag CI reruns all qualification jobs; the publish job checks main
   ancestry and version, verifies the package, then runs locked Cargo
   publication with the secret. It checks the registry checksum and a
   fresh consumer using crates.io only before creating the GitHub release.
   A rerun may skip an existing upload only if the published checksum is
   identical and not yanked. If any gate fails, investigate; do not
   blindly retry or create a different tag for the same version.
5. Coordinate exact downstream dependency changes to `chessdb = "=0.1.0"`
   and `gigachess = "=0.4.0"`. Do not advance CBVault/PlyByte publication
   merely because ChessDB is published.

Use protected release tags and restrict tag creation to authorized
maintainers where repository rules permit. Prefer crates.io Trusted
Publishing when available after bootstrap; this initial workflow uses
the explicitly requested token secret. Revoke temporary credentials
after first publication or migrate to short-lived credentials.

API stability is pre-1.0; breaking changes require documented migration
and a new minor version. No physical database migration is implied.
