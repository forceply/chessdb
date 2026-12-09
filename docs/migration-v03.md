# Migration from ChessDB 0.2 to 0.3 (candidate)

This breaking pre-1.0 release retains one shared semantic API, not one
required execution engine. The core crate defines logical records, typed
queries, inventory/metadata semantics, capabilities, borrowed read contracts,
cursors and native extension negotiation. Move reusable execution helpers
to chessdb-exec; independent driver tests belong in chessdb-conformance.
Drivers can implement native execution without the reference execution
crate. Applications must not depend on its internal planner structures.

Update the complete dependency family together and verify a single public
GigaChess/ChessDB crate identity in Cargo's resolved graph. The proposed
GigaChess 0.5 safety revision must be qualified first; temporary Git
dependencies are development-only. Earlier tokens are not compatible with
CDBCUR04. Reopen a fresh query page instead of migrating opaque tokens.
The standard experimental profile revision is 0.3.0.

An explicit requested annotation inventory is authoritative per predicate;
default-inventory refusal does not override an accepted explicit inventory.
Request, driver and visitor errors remain distinct. Native move-event
extensions are under independent consumer qualification; arbitrary custom
predicate composition is not implied.

This is not a frozen API declaration. Final migration examples, package
metadata, coherent dependency pins and actual archives must be qualified
after the second architecture review.
