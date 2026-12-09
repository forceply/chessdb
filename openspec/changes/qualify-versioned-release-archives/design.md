# Design

1. Establish an immutable bill of materials with versions, exact commits,
   package hashes, dependency order, supported targets and MSRV.
2. Use separately versioned GigaChess optional-parallel package; normal default
   stays parallel. A fresh ChessDB core-only installation must resolve no
   Rayon, Crossbeam, execution or conformance crates in normal/build graph.
3. Stage ChessDB, chessdb-exec and chessdb-conformance as independently
   packaged 0.3.0 artifacts. Do not substitute copied source or workspace-only
   patches. Validate package contents, public entry points and literal README
   example from fresh consumer and empty Cargo home.
4. Stage exact selected native driver packages and their actual native
   dependencies, including Heed/LMDB sys. Verify cross-platform linking,
   package identities and native application-facing operations. Either
   qualify a public ScidVault opener or exclude it explicitly from release.
5. Require exact-source correctness, unchanged historical and performance
   gates, independent approval, and explicit owner publication authorization.
