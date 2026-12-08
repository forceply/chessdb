# Owned metadata layout: scalar inline / rare heap

Review F-02. This is a logical exchange experiment, not a database
storage format, or an accepted replacement for native execution.

## Hypothesis and scope

CBVault's current logical decoder allocates AdditionalMetadata on every
playable record to preserve event date, award method and reported
full-move count. These are meaningful facts, including explicit Missing,
Unsupported and Undecodable states. Dropping the allocation by discarding
them is invalid. Indexed metadata queries do not construct this record.
PlyByte's P0LAB07 supplemented and extended physical codecs require
independent replacement; they must not follow public Rust layout changes.

Prototype: inline AdditionalMetadata in RecordAttributes, with typed
scalar fields and optional boxed MetadataDetails containing additional
rating kinds, provenance and undecodable-text evidence. No new semantic
authority or compatibility shim. Existing logical and serde tests pass
(86 tests, Rust 1.88; strict Clippy 1.97.1). The prototype still permits
duplicate legacy move count authorities pending F-09. Its public serde
layout changes and must not be used as a physical codec.

## Workload

External safe-consumer diagnostic except the instrumented global
allocator wrapping System. Allocation measurement is separate from
timing (tracking disabled for timing); counts requested allocation
bytes, not peak RSS. 100,000 independently generated records with
empty game bodies and no owned names; bare authored, scalar-only
import-shaped, and scalar plus rare details on 25% of records.
Independent expected digest of scalar states, ratings, and text errors;
existing tests cover record equality, provenance, and full logical
serde roundtrip. This is synthetic and not a CBVault retrieval claim.

Same compiler and dependency graph, isolated target directories,
15 randomized A/A2/B process blocks for each of 12 cells. Median of
three timed iterations after one discarded warmup. Bootstrap 95%
interval on paired median ratios. A focused 30-block repeat for
bare bulk uses the same executables. Shared aiserver, CPU affinity
in raw receipts. Recover exact source revisions in receipt.json;
build.py uses the corresponding named worktrees.

## Findings

- AdditionalMetadata 136 -> 48 bytes; RecordAttributes 328 -> 368;
  PlayableRecord 672 -> 712 bytes (+5.95%). No extra fields in physical
  storage are implied.
- Scalar bulk: 100001 -> 1 allocations, requested bytes 80.8 -> 71.2
  MB, paired latency -19.30%. Scalar stream: 100000 -> 0 allocations,
  13.6 MB -> 0, latency -19.63%. Scalar scan -16.34%, clone -15.63%.
- Rare bulk: 175001 -> 100001 allocations, 91.8 -> 84.6 MB,
  latency -20.39%. Rare stream -13.80%, clone -18.47%;
  rare scan inconclusive (-2.80%).
- Bare bulk: same one allocation but 67.2 -> 71.2 MB. First timing
  +7.72% [1.0381,1.0868]; repeat +5.89% [0.9414,1.0938],
  inconclusive repeat but structural memory overhead confirmed.
  Bare clone +5.62%, interval includes parity.
  No compensation between record profiles.

## Disposition

Reject promotion of the universal inline scalar representation as
currently laid out. Keep the measured prototype on its isolated branch
and the current core representation unchanged. Explore a smaller single
metadata authority and a borrowed logical exchange path rather than
forcing all bare records to carry the extra 40 bytes. Qualify physical
codec alternatives independently in PlyByte; do not serialize this
prototype into P0LAB07. Native CBVault allocation/throughput,
PlyByte size/indexing and SCID rich-data gates remain open.
