## Context

Source: PlyByte 0d36b3067bfe9f429ba80cf29b4bb76607020c51.
The existing common source already has no backend dependency. Extract only
relevant source/manifest/license/readme history; retain historical receipts
in the original repos. Published GigaChess 0.4.0 has the qualified native
primitives.

## Goals / Non-Goals

Goals: single nominal type identity, clean native crate, clear documentation,
independent CI and release gates, preserved source provenance.
Non-goals: new chess rules, query grammar, storage engine, format migration,
unqualified classifier execution or automatic downstream releases.

## Decisions

- Package name chessdb, Rust 2024, MIT, exact GigaChess 0.4.0. Preserve
  current source semantics; only documentation/metadata changes.
- Default and active-lanes tests across six platforms; verify MSRV,
  rustdoc and real Cargo archive consumer. Downstream CI uses exact public
  backend source pins in disposable runner checkouts, aligning the common
  dependency and GigaChess; never mutates their authoritative branches.
- Release on a version-matching v-tag reachable from main only after all
  CI jobs succeed. Token secret CARGO_REGISTRY_TOKEN is available only to
  the publish job. Verify registry metadata and archive checksum; no
  publish on ordinary push/PR. Release tag is an explicit approval boundary.
- Future consumer updates use one exact ChessDB identity; migrate the old
  alias only once both engines pass the new compatibility gates.

## Risks / Trade-offs

Extraction rewrites commit hashes but preserves authors/messages and source.
The new package identity requires coordinated lock updates. Registry-only
consumer validation follows actual publication. Public CI benchmarks cover
semantic integration, not new corpus performance claims. Unsupported
annotation scopes and native source coverage remain explicitly bounded.
