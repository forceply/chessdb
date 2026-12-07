# Focused performance regression investigation

Status: recommended experimental execution design; full native release gate open.
This study does not substitute for the OpenSpec A/A, A/B, static generic and
runtime boundary, cold/warm, allocation, resource and cross-platform matrix.

## Immutable revisions

- Original native baseline: PlyByte e5188aabbff40aedabf433ac7ce674420f8540d3;
  published ChessDB 0.2.0, original locked graph.
- Historical suspect: PlyByte 745e215586ab59baea7ed558eda640f5aa5a8192,
  ChessDB 077437146fae4386294e8368954f82612f1cdb7b.
- Previous coordinated candidate: PlyByte 9fa3918f2c8de299f76d912070ef62c864dfdba5,
  ChessDB 9fbcb16882f4b3f967b1299a9bbcb98453e3647c.
- Compact-only experiment: ChessDB 4f74c732ad2e0ba741b8134efb45c0f9f24cd2c1;
  PlyByte 9d4cbcbbb612c1e66e12883d01de2b55a85d50aa.
- Initial rank experiment: ChessDB 863c00cf65ca1a2727bdbe702080c1860fb06288;
  PlyByte 2953346b9a4de19a9f7771a2c56ec8976cccff14.
- First count specialization: ChessDB af1f68ac34f311d2bacae991a995c9aac1c1e8f8;
  PlyByte ea48fc5fbe966446c56e295c23daea3cf4cc751a.
- Final source: ChessDB 6e4628ffea5c26cba6695529c0ff9918a2c8d1ba,
  CBVault 42a131ad0b3471a8b52481f975e86214a5ba8dae,
  PlyByte 66aa8144ade60860671e813484295282f6f03874.
  Experimental branches only; no publication or production merge.

## Reproduction and findings

Hosted repeat 47899867842 failed at startup without jobs. Local Linux x86-64
reproduction on aiserver used Rust 1.97.1 (8bab26f4f), identical unchanged
p3_ranked_explorer source and locked release builds, one frozen baseline-created
100k Reference fixture (SHA-256 in the raw reports), CPU 3 affinity, 30 randomized
rounds per cell with the baseline executable twice (A and A2). Each invocation
checks independent expected IDs, occurrence coordinates, continuation, count
and page identity. Fixture hash checked before/after. Shared-host noise remains
substantial; intervals are exploratory percentile bootstrap intervals for
paired medians, not formal equivalence tests or multiplicity-adjusted tests.

Original suspect: none of the five historical slowdown signals repeated with
a 95% interval entirely above 1. Later candidate had an e4 next-page flag
in one run. Profiled native work counts were unchanged. No unique causal
attribution of the small end-to-end flags is established.

Actual structural costs identified: inline extension descriptor increased
RecordAtom and Expr from 112 to 136 B, Query 120 to 144 B, Cursor 280 to 304 B,
PageRequest 296 to 320 B on this compiler. Static descriptor reference
restores original layout; typed extension negotiation and canonical byte
identity remain unchanged. Compact-only timing is mixed, not a proven speedup.

RankedPage<T> is the common driver execution SPI. One bounded ranked map
carries canonical keys and optional native payload. Cache cursor boundary and
worst retained key outside the per-record tree traversal. Native engines can
supply precomputed canonical keys; independently ordered engines may still
use PageRequest::finish_ordered. One semantic query, sort, cursor and result
contract; no mandatory generic scan, ranking, materialization or dispatch.

Initial rank experiment improved ranked workloads but regressed count-only
probe by approximately 84%. Rejected as a tradeoff. Specialize ID counting,
then explorer counting, separately from ranked/aggregate execution; explicit
inlining allows the caller to optimize pure count loops. Final isolated probe
has eight faster cells (20 randomized rounds; each arm measures eight scans
after two warmups, independent full sort checks exact results, synthetic
100k rating records). Paired median reductions roughly 29–47% for ranked
operations, 60% for explorer-only count, and 96% for pure ID counting.
The last figure is compiler loop optimization in an artificial all-match
counter, not native database speed. No database-wide speedup inferred.

Final native repeat (repeat-split-native.json.gz): five flagged cells exact
parity. Paired median changes: e4 first -2.83%, e4 counted -6.79%, e4 next
+0.93%, OR counted +1.20%, NOT first -3.58%. All slowdown intervals include
1. A/A itself varies substantially (up to +7.90% paired median); do not claim
zero regression. NOT first has a negative interval on this run. Full native
matrix, dedicated-runner repeatability, allocation and code-generation review,
CBVault equivalent performance and full application evidence remain open.

## Reproduce local probes

Build exact baseline and experiment workers with
cargo +1.97.1 build --locked --release -p plybyte-native --example p3_ranked_explorer
from separate worktrees, copy to bins/baseline and bins/ranked-split.
Generate the fixture with bins/baseline create fixture.pb 100000 reference.
Run repeat_split.py from the directory containing bins and fixture.pb.
Other repeat scripts retain original arm names. For ranking-only probe,
compile rank_probe.rs with rustc +1.97.1 --edition=2024 -O, --extern chessdb
and --extern gigachess pointing to each matching locked release rlib and
-L dependency to its release dependencies. Use rank_pair_split.py after
placing baseline, latest, compact and split-count probe binaries under
bins/rank-<name>. The final probe compiled the same final Rust source via a
disposable path override in the PlyByte locked dependency graph, before adding
the last test-only change. Native final binary used the exact Git pins.
All raw files are gzip-compressed; raw-receipt.json gives uncompressed hashes.
Do not compare per-profile clock measurements directly to unprofiled latency.

Local tests: ChessDB 64 all-feature tests on Rust 1.88 and strict Clippy
on 1.97.1; CBVault 36 targeted query tests; PlyByte 12 canonical/identity
and four cross-driver tests. Hosted exact final native workflows dispatched.
PlyBridge and BlindBase are not yet repinned to the performance experiment.
