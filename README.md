<p align="center">
  <img src="https://raw.githubusercontent.com/forceply/chessdb/main/assets/logo.png" width="220" alt="ChessDB logo" />
</p>

<h1 align="center">ChessDB</h1>

<p align="center">
  <strong>A storage-independent Rust API for chess databases.</strong><br />
  Typed queries · precise game semantics · native execution primitives · driver conformance.
</p>

<p align="center">
  <a href="https://github.com/forceply/chessdb/actions/workflows/ci.yml"><img src="https://github.com/forceply/chessdb/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://crates.io/crates/chessdb"><img src="https://img.shields.io/crates/v/chessdb?style=flat-square&color=blue" alt="crates.io version"></a>
  <a href="https://docs.rs/chessdb"><img src="https://img.shields.io/docsrs/chessdb?style=flat-square" alt="API documentation"></a>
  <a href="https://github.com/forceply/chessdb/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" alt="MIT license"></a>
</p>

<p align="center">
  <a href="https://forceply.com/libraries/chessdb"><strong>Project website</strong></a> · <a href="https://forceply.com/developers">Developer recipes</a> · <a href="https://forceply.com/benchmarks">Benchmarks</a>
</p>

---

The latest published contract family is [0.5.0](https://docs.rs/chessdb/0.5.0/chessdb/). The versioned 0.4 guides below remain historical; consult the matching API documentation for 0.5.0.

ChessDB is the common Rust foundation for interoperable chess database
readers and search engines. It defines typed queries, precise occurrence
and annotation semantics, reusable matchers and bounded execution primitives.
Native backends can retain their own storage, indexes, replay and scheduling
while accepting the very same Rust query types.

## ForcePly ecosystem

ChessDB defines the contracts; storage engines retain their own native execution.

- [GigaChess Rust](https://github.com/forceply/gigachess-rs) — Shared chess rules, compact positions and moves2.
- [CBVault](https://github.com/itshak/cbvault) — Read ChessBase databases, opening books and archives directly.
- [ScidVault](https://github.com/forceply/scidvault) — Read SCID v3/v4/v5 and export fresh SI4 databases.
- [PgnVault](https://github.com/forceply/pgnvault) — Parse, validate, stream and edit PGN; optional native ChessDB driver.
- [PlyByte (experimental)](https://github.com/forceply/plybyte) — Writable transactional database engine; not yet published, with no stable format guarantee.

ChessDB depends on GigaChess, not on any driver. There is no mandatory wrapper layer or intermediate conversion. Choose only the libraries you need. Each is independently distributed; check the compatibility matrix before combining different published Rust versions.

[Explore ForcePly](https://forceply.com/libraries) · [Architecture and compatibility](https://forceply.com/developers#compatibility)

## The 0.4 contract family (historical guide)

The 0.4 architecture separates three independently selectable crates:

| Crate | Responsibility | Documentation |
| --- | --- | --- |
| [`chessdb`](https://crates.io/crates/chessdb) | Portable contracts, logical records, typed queries and lightweight semantics | [API](https://docs.rs/chessdb) |
| [`chessdb-exec`](https://crates.io/crates/chessdb-exec) | Optional compiled matching, replay, ranking, prepared opening rows and aggregation | [API](https://docs.rs/chessdb-exec) |
| [`chessdb-conformance`](https://crates.io/crates/chessdb-conformance) | Independent golden-fixture checks for driver tests | [API](https://docs.rs/chessdb-conformance) |

Core does not depend on either other crate. Native consumers use their own
execution or opt into the reusable algorithms. Existing 0.2.0 and 0.3.0 users must use their version-matched documentation.

## Installation (0.5)

Use the version-matched 0.5 contract family from crates.io (see [releases](https://github.com/forceply/chessdb/releases) for availability):

```toml
[dependencies]
chessdb = "0.5.0"
# Optional native execution helpers:
# chessdb-exec = "0.5.0"

[dev-dependencies]
# Optional independent conformance checks:
# chessdb-conformance = "0.5.0"
```

The 0.5 API advances the experimental pre-1.0 contract. The published 0.5.0 family uses
GigaChess ^0.6.0 with default features disabled in the common contract. Fresh
compatible resolution selects GigaChess 0.6.1; existing applications pinned to
0.6.0 must update their lock/pins together with their native drivers. The
workspace lock uses 0.6.1; older currently published drivers retain their
explicit 0.6.0 pin until their own qualified releases. No new ChessDB release
is required for the semver-compatible GigaChess patch.

## Quick start (0.5 contract)

This example targets the 0.5 contract, not earlier 0.x APIs.
For the published release, use the documentation at the matching release tag.

Build a typed record query combining rating and annotation constraints.
This example constructs and validates the query; execution is supplied
by a compatible native database reader.

```rust
use chessdb::annotation::{Criterion, Inventory, Predicate, Scope};
use chessdb::metadata::{PlayerSide, RatingKind};
use chessdb::query::{Expr, MetadataAtom, Query, RecordAtom};

let rating = Expr::atom(RecordAtom::Metadata(MetadataAtom::Rating {
    side: PlayerSide::White,
    kind: RatingKind::ELO,
    min: Some(2400),
    max: None,
}));
let comment = Expr::atom(RecordAtom::Annotation(Predicate::new(Scope::Any, Criterion::WholeWord("sacrifice".into()))));
let query = Query::new(rating.and(comment))
    .with_annotation_inventory(Inventory::StoredLogical);
query.validate().unwrap();
```

See [API stability and extension policy](docs/api-stability.md), [the executable example](examples/typed_query.rs) for the same query
and [backend integration](docs/backend-integration.md) for capability
validation, borrowed evidence, exact positions and native execution.

## What is implemented?

- Typed record-level Boolean expressions and simultaneous board predicates.
- Metadata, fragments, Material, exact positions and terminal predicates.
- Inclusive move windows, persistence, explicit move numbering and branch-local occurrences.
- Annotation kinds, text/symbol predicates, whole-word matching, attachment identity and inventory coverage.
- Three-valued truth; unknown and unsupported facts are not definite absence.
- Snapshot-bound portable cursors, bounded result collection, independent opening statistics, ranked rows, exact counts and explicit owned prepared opening exploration (`PreparedOpeningExplorer`).
- Borrowed native record/annotation/variation access contracts; reusable replay and material matching.
- Move-event and bounded sequence witness contracts for future native search extensions.

Capability support is **backend-specific**. This crate does not itself
read PGN/CBH/2CBH files, manage LMDB, index games, or claim full ChessBase
search-box equivalence. Move-event/sequence contracts are not an executable
Manoeuvres or Strategy query language. Individual native medal identities
and proprietary classifiers require separately qualified definitions.

## Correctness and performance

- Preserve Board96 and canonical moves2 from GigaChess. Variant identity
  must be explicit for Chess960 positions without castling rights.
- Compile predicates once; prefer borrowed views and bounded scratch.
  Backend-specific indexes and conservative pruning remain in each engine.
- Exact membership and attributed witnesses take precedence over speed.
  Unknown data cannot become a positive match under negation.
- Native source annotation inventory is different from stored logical
  annotations. A negative result against an imported projection does not
  prove absence in the original source.
- The library is safe Rust (`#![forbid(unsafe_code)]`); performance is
  measured with independent oracles and equivalent native workloads, not
  promised universally.

The original common implementation was qualified with both native backends
and adopted experimentally in BlindBase. See [provenance and compatibility](docs/compatibility.md)
for exact source pins and limitations. The 0.4 foundation is qualified across Linux, macOS and Windows (x64 and ARM64), including Rust 1.88 and actual registry archive consumers. Native driver adoption and performance qualification remain separate; see the compatibility matrix and each driver's releases.

For existing applications, see the [0.4 migration guide](docs/migration-v04.md) and [changelog](CHANGELOG.md). The prepared explorer is optional: callers can reuse an owned, resource-bounded snapshot-bound preparation across read sessions, without replacing ordinary opening operations.

## Development

Rust 1.88 minimum (verified by CI); CI also checks the pinned contemporary
toolchain on Linux, macOS and Windows, x64 and ARM64.

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo run --locked --example typed_query
cargo doc --locked --workspace --no-deps --all-features
```

Use [OpenSpec](https://github.com/Fission-AI/OpenSpec) for semantic or API
changes. See [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md).
Release policy: [docs/releasing.md](docs/releasing.md).

## Stability and license

ChessDB 0.x is an experimental developer preview. Capability matrices,
logical query semantics and cursor contracts are documented; breaking
changes may require a new minor version before 1.0. Native database
physical-format compatibility belongs to the corresponding backend.

MIT — see [LICENSE](LICENSE) and [NOTICE](NOTICE). We preserve the
original CBVault and PlyByte contribution history.


See the [0.3 migration guide](docs/migration-v03.md) for earlier version-specific changes.
