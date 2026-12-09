# ForcePly release readiness — 2026-12-09

This is a coordination ledger, not publication authorization. Repository
ownership is as shown; the ForcePly organization contains ChessDB, PlyByte
and ScidVault. Other related public projects remain under itshak; do not
transfer them without an explicit owner decision.

## Verified public package status

| Project | Canonical repository | Published | Planned |
| --- | --- | --- | --- |
| ChessDB | https://github.com/forceply/chessdb | 0.2.0 | 0.3.0 core/exec/conformance |
| GigaChess Rust | https://github.com/itshak/gigachess-rs | 0.4.1 | 0.4.2 |
| CBVault | https://github.com/itshak/cbvault | all four crates 0.5.0 | 0.6.0 proposed |
| PlyByte | https://github.com/forceply/plybyte | none | 0.3.0 native family |
| ScidVault | https://github.com/forceply/scidvault | none | 0.1.0, separately scoped |
| PlyBridge | https://github.com/itshak/plybridge | none | separate product milestones |
| GigaChess TS | https://github.com/itshak/gigachess | npm 0.7.1 | unchanged |
| GigaBoard | https://github.com/itshak/gigaboard | npm 1.9.0 | unchanged |
| Swift GigaChess | https://github.com/itshak/swift-gigachess | FFI binary 0.1.2 | Swift semantic package candidate pending |

Verified registry metadata directly; GitHub GigaChess TS latest release
tag is 0.7.0, behind npm 0.7.1. Investigate provenance of published npm
0.7.1 and create its matching tag/release only if the exact source and
archive identity are established. Do not invent or move historical tags.

## Completed public documentation

Updated nine main READMEs, descriptions, topics and registry homepages.
PlyByte previously had no public README or LICENSE; added a development
landing page and its existing MIT license. Corrected CBVault 0.5.0 release
notes, changelog and CLI README; GigaChess 0.4.1 changelog now has its
publication date. Canonical links use forceply/chessdb and forceply/plybyte.
Removed unqualified comparative superlatives from About descriptions and
leading README claims; retained versioned evidence and stated limitations.
Historical evidence and immutable package archives are not rewritten.

Separate candidate documentation commits, to integrate as patches after
source selection (not merge competing runtime changes):
- CBVault [914df6a](https://github.com/itshak/cbvault/commit/914df6ac103edf5661e2117d1e271f228357796e)
  includes all crate READMEs, versioned migration/release guide and changelog.
- PlyByte [a187d00](https://github.com/forceply/plybyte/commit/a187d00b814e0ca18e0adb5543ae025b9ad230c2)
  updates release instructions and final acceptance.
- ScidVault [a42641a](https://github.com/forceply/scidvault/commit/a42641ae1e048339351b6f5afbfafd1d778f471a)
  clarifies scope and independent publication checklist.
- ChessDB staged [ed2fed7](https://github.com/forceply/chessdb/commit/ed2fed7)
  has the versioned foundation README, stability policy and manifest metadata.
  Exact [archive matrix](https://github.com/forceply/chessdb/actions/runs/48269250093)
  passed 8/8. Any final packaged documentation changes require exact new receipts.
- Contributor OpenSpec [339330f](https://github.com/itshak/cbvault/commit/339330f32e91865d3d850fec17f3992443117787)
  adds missing normative spec delta and design; prior Linux job failed
  OpenSpec validation, not the Rust event tests. Requalification required.

## Release blockers and outstanding work outside native timing gates

1. Version and dependency identity: CBVault source is still 0.5.1 with
   temporary ChessDB Git patches. Finalize 0.6.0 exact registry dependency
   graph and update registry-rehearsal.yml (hardcoded 0.5.0, ChessDB 0.2.0,
   GigaChess 0.4.1). PlyByte check-release-rust.py still hardcodes ChessDB
   0.1.0/GigaChess 0.4.0/CBVault 0.5.0 and uses unpacked path patches:
   correct the consumer and distinguish path-based archive tests from
   real registry consumers. Supersede historical coordinated release pins.
2. Repository transfer: ChessDB published 0.2.0 manifest metadata points
   to the old redirecting URL, which cannot be rewritten in crates.io.
   New 0.3 archives already use the canonical URL. Verify trusted publisher
   configuration/ownership after transfer. New split crates require
   initial namespace bootstrap and authorization; no secrets inspected
   or exposed. Verify all new package names, including native binding crates.
3. Contributor API: complete independently reviewed event/sequence and
   annotation extension boundary, special move facts and explicit refusal.
   Publish a version-matched migration example and contribution guide.
   Contact Tulio Vianna (identified from accepted public PRs) only after
   exact CBVault tag, not an experimental commit.
4. Actual packages: qualify the final source with exact published
   GigaChess 0.4.2 and ChessDB 0.3.0 family; repeat native correctness,
   latency/resource, independent package/CLI and six-platform/MSRV gates.
   Final README claims must describe the exact measured corpus and source.
5. ScidVault public scope: publish=false remains intentional; confirm SCID3/4
   read and fresh SI4 creation, provenance, historical fixtures and final
   dependency identity. No SCID5 claims in 0.1.0.
6. PlyByte public main now a landing page, not the final implementation.
   Reconcile it and docs-only main histories with accepted candidate branches
   without dropping either history; ensure exact release tag is on main.
7. Publication workflow: validate exact approved archive verification,
   protected environment credentials and dependency order. Do not enable
   publication or create tags until respective gates. No Python/npm releases
   of native drivers in this cycle.

## Latest native performance evidence

9e9aec0 [consolidated 48296706666](https://github.com/itshak/cbvault/actions/runs/48296706666)
17/18, scale 4824 classic random-moves adverse CI [1.002119,1.037969].
[Original 48296711651](https://github.com/itshak/cbvault/actions/runs/48296711651)
has three failure jobs at audit: standard and smoke classic random-moves,
smoke classic stream-keys/1. The latter CI [1.000558,1.005529].
Keep gates unchanged and continue remediation; no release claim.
