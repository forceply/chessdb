# Releasing ChessDB

The foundation publishes three crates in dependency order: chessdb,
chessdb-exec, chessdb-conformance. Ordinary pushes and qualification runs
do not publish. A release is not established by a Git tag alone.

1. Align manifest versions, lockfile, changelog, documentation and
   dependency identities. Run formatting, lint, documentation and relevant
   integration checks. Qualify actual normalized package archives with
   the Staged breaking release archives workflow: packager, six target
   configurations and Rust 1.88. All eight jobs must pass for the exact
   source. Earlier driver qualification does not certify a new dependency
   combination.
2. Verify the approved GigaChess prerequisite is published, non-yanked
   and matches the exact archive checksum. A staged upstream archive is
   not proof of publication.
3. The existing publishing workflow is Publish approved ChessDB foundation
   (publish-foundation.yml). It validates exact qualification receipts,
   requires the matching version tag in main ancestry, and uses the
   existing repository publication configuration: Trusted Publishing for
   the already registered chessdb crate, the existing Cargo registry
   credential for the first publication of chessdb-exec and
   chessdb-conformance. The CHESSDB_PUBLICATION_ENABLED repository
   variable must be enabled by
   the maintainer. The workflow uses the crates-io environment; required
   reviewers are controlled by the repository owner in GitHub settings.
   The current owner configuration requires no deployment reviewers.
   No additional approval prompt is required after release dispatch.
   Do not place credentials in source, workflow inputs or logs.
   A newly published crate can adopt Trusted Publishing later after the
   owner has configured its crates.io publisher.
4. Dispatch the publication workflow for the matching tag with the exact
   successful staged qualification run ID and publish=true. The three
   crates are published and verified in order. An existing version can
   be skipped only when its registry checksum matches the qualified
   archive and it is not yanked. A clean registry-only consumer must
   succeed before the GitHub release is created.
5. Qualify native driver adoption independently. Do not advance CBVault,
   PlyByte or ScidVault publication merely because ChessDB is published.

API stability is pre-1.0; breaking changes require a documented migration
and a new minor version. No physical database migration is implied.
