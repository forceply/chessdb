# Canonical exact-position piece bitboards (ScidVault F10)

Origin: https://github.com/forceply/scidvault/blob/cf29b7d0e36bfbfa64fefe95b3af141249e9b5a3/docs/qualification/cross-library-performance-ledger.md

## Decision

Add only the independently useful const, inline ExactPosition::piece_bb
(Color, Role) -> u64, not an extra pawn-specific alias, planner, certificate
or storage representation. White-first array offset is private; GigaChess's
Color indexing is Black-first, so the accessor maps explicitly. No extra
fields, no change to from_board, holds, key, identity or comparisons.
Driver must not interpret the key bytes in production. Native reachability
certification, home-rank masks, error policy and admission remain native.

## Correctness and code generation

Full-feature workspace: 86 tests passed on Rust 1.88. Strict Clippy 1.97.1
passed after removing benchmark-only clone on Copy Board. New three tests
cover asymmetric boards, active Chess960 castling rights, explicit
castling-free Chess960 identity, custom starts, two colors of all four
promotions and legal EP, unusual material, >6000 deterministic legal
positions, all 12 masks per position, historical key oracle, unchanged key
and equality. The benchmark also independently checks each extraction on
8192 positions before timing.

Optimized x64 external consumer: dynamic color+role extraction is one
indexed load with a conditional color offset, no bound check or key
serialization call. Specialized pawn mask pair only uses the two relevant
bitboards and the driver's native bit transformation. Old path calls
key() with a 104-byte stack buffer. Assembly retained.

## Microbenchmark

30 randomized process blocks per case, A/A2/B, 524288 operations per scan,
median of eight scans after two warmup scans. Same release compiler, pinned
GigaChess, separate target directories to avoid Cargo path-package artifact
identity collisions. A/B matcher checks compare pre-accessor and candidate
libraries; extraction arms use the same candidate executable.
Paired ratio median, bootstrap 95% intervals:

- Home pawn masks: 0.6910 [0.6691,0.7300]; runtime role 0.5265
  [0.5102,0.5402]. Faster isolated extraction, not a DB throughput claim.
- Exact holds 1.0053 [0.9909,1.0456]; mixed holds 1.0518
  [0.9390,1.1093]. Inconclusive; no source change to matcher.

## Native SCID A/B (diagnostic, not final release qualification)

Recover exact ScidVault cf29b7d and its older common pin 9412b82 in
detached worktrees. Apply scid-core.patch (accessor only) to old common,
and decompressed scid-dependency.patch.gz to both SCID arms. The only difference between
arms is scid-consumer.patch (replace two key-derived pawn extractions).
Keep same lock graph except local source identity. Build reachability_session_bench
with Rust 1.97.1 --release --locked and preserve executable A before applying
consumer patch to build B. No production dependency change. Fixture three
files from official oracle commit and SHA256 in official.sha256, verified
before and after runs. Do not upload proprietary data.

Both arms certify 1339 records, 168 bytes; original harness compares plain
and prepared exact counts, first page IDs, continuation presence, opening
rows and statistics. Initial/e4/d4/c4 counts 1339/267/890/76. All repeated
runs passed these assertions and common count/certificate fingerprint.

Two independent 12-block randomized A/A2/B comparisons on separate CPU
affinities (see receipts/scripts); each process has eleven interleaved
plain/prepared repetitions, discard first, median of ten; bootstrap over
12 process medians. 24 operation/mode cells per repeat. First run flags
initial unprepared exact count +5.40%, interval [1.00048,1.16648],
A/A +3.36% with wide interval. Accessor is not called on this unprepared
path (driver.rs 530-535). Second run does not reproduce this flag
(-1.51%, interval includes one), but flags prepared c4 first +3.19%,
interval [1.0034,1.2978]. First run for this cell +0.12%, interval
includes one. All other intervals include one. These are noisy,
non-reproducing flags, not proof of universal equivalence; no confirmed
causal attribution. Full current native graph, controlled repeat, multiple
platforms, larger corpora and allocation/footprint gates remain open.
The accessor is approved only as an additive remediation candidate based
on semantics, codegen and isolated timing; do not promote an unqualified
driver or publish the new common revision.
