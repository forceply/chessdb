# Execution boundary and native rank-key experiment

## Scope and exact source identity

A = pre-split ca5469f. A2 = identical executable, independently scheduled.
B = extracted B-tree executor b781e09 (all six platforms + MSRV passed,
Actions run 48024061169). H = heap experiment 9f98625. H2 = heap with
cached rejection threshold 6599fd6. K = generic facade with canonical
sort-key constructors and checked count helper, 0692deb.
N = same K source, driver chooses a native strongest-rating key and
mode-free count before the loop. Candidate cherry-pick recorded in receipt.
D = intermediate local direct collection experiment, not a final source
checkpoint; it adds MatchCount and always-inlines RankedPage::push on B.
Do not treat D as a qualified revision.

The input is synthetic: 100,000 generated records, strongest-player sort,
missing ratings, repeated ratings, stable numeric tie-break, native
explorer rows at ply 513. An independently sorted vector validates each
page and count. Original run prefilters fixture before scanning.
Selective runs perform the same rating-derived membership test inside
every timed scan. Counts use runtime selection, not a known corpus length.
Each process times ten scans, discards first two, reports median of eight.
Thirty paired randomized rounds per cell, one logical CPU via taskset,
bootstrap interval over paired median ratios. The host is shared.
The exact compiler is Rust 1.97.1, ordinary release libraries and rustc -O
external consumers. All arms retain the same GigaChess optional patch.

Scripts are preserved as executed in /tmp/chessdb-extraction-bench and
use named worktrees on aiserver. For reproduction, recover the exact
commits from receipt.json. build-selective.py and build-key-facade.py read
the historical rank_probe.rs from A and construct their consumer sources;
build-native.py reads the generated selective B probe. The original
build.py was extended after the first run to build H2 rather than H;
recover H via 9f98625. D used a transient source edit, as described above;
the other arms resolve exact committed source. Raw data and exact generated
selective probes are retained. No proprietary datasets are used.

## Findings

- Splitting the crate did not alter membership or cursor parity. However,
  selective small explorer first/next were +5.4%/+2.5%, and ID/explorer
  count-only +7.8%/+6.4% in the first selective repeat. A/A noise was
  far smaller. These were real microbenchmark flags, not waived.
- Universal BinaryHeap replacement rejected. The original prefiltered
  probe had +48.5%/+59.6% small explorer flags. Cached threshold variant
  did not resolve selective small-page or count flags. Large ID pages
  can benefit; no blanket change of collector is accepted.
- Mode-free MatchCount resolved isolated count overhead; direct generic
  RankedPage without a preselected key did not resolve small rank flags.
- Canonical native SortKey constructors remove the synthetic MetadataView
  requirement and share one canonical ordering implementation with Sort::key.
  ID, year ascending/descending, both single ratings, strongest rating,
  partial date ascending/descending are tested against independent golden
  order. Malformed/unsupported values fail closed, missing values last,
  maximum u32 rating handled without overflow.
- In the last selective A/A2/B/K/N repeat, all eight K and N confidence
  intervals were below baseline. K median reductions 3.54%–9.17%;
  N 11.86%–38.03%. K's 1,000-row cells are slower than B's temporary
  gains but faster than A. This does not establish a universal performance
  improvement or justify trading one regression for another.
- Revisions affect inlining, rank key construction and mode dispatch.
  We have isolated viable alternatives and restored the flagged synthetic
  paths relative to A. We have not uniquely attributed every cycle of
  the previous slowdown or completed assembly/allocator qualification.

## Gate

Keep BTreeMap pending a wider ranking workload and native measurements.
Adopt K as an experimental remediation candidate and prefer direct native
keys/counts in downstream experiments. No final performance acceptance:
real CBVault/PlyByte/SCIDVault corpora, multiple sorts, cold/warm, allocations,
code size, parallelism, correctness and application adoption remain required.
The old generic collector modes are not frozen. They may be removed when
native drivers adopt independent operations. No publication.
