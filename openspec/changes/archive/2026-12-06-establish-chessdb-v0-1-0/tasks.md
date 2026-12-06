## 1. Extraction and project setup

- [x] 1.1 Preserve filtered shared source history and original copyright; verify source tree.
- [x] 1.2 Rename package chessdb, version 0.1.0; use published GigaChess 0.4.0.
- [x] 1.3 Initialize regular OpenSpec tooling, AGENTS, documentation and example.

## 2. Qualification and release

- [x] 2.1 Generate locked registry dependency graph; run local fmt, lint, tests and rustdoc.
- [x] 2.2 Configure six-platform, MSRV, real archive/consumer and downstream CI.
- [x] 2.3 Configure version-tag gate, registry secret, checksum verification and release notes.
- [x] 2.4 Verify all initial public workflows; record exact receipts and limitations.
- [x] 2.5 Configure repository description, topics and contribution/security settings.

## 3. Handoff

- [x] 3.1 Document exact source migration and release procedure; preserve existing backend pins.
- [x] 3.2 Record acceptance, leaving release tag and registry upload to the accepted tag boundary.

## Qualification receipt

Initial source and workflow commit 0d1af8a; all nine public jobs passed in [47686876878](https://github.com/itshak/chessdb/actions/runs/47686876878). The publish job skipped the ordinary push. Local 42 tests per feature configuration, Clippy, rustdoc, package verification, external consumer, publish dry-run and positive/negative tag checks passed. Publication remains deliberately gated on an accepted matching tag and repository token; no upload or tag performed. See evidence/qualification/47686876878.
