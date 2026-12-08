# Optional metadata follow-up: one box vs inline single rating

See canonical-metadata-study for original source and native diagnostic.
The native physical, borrowed interchange and owned logical representations
remain independent. All revisions in receipt.json.

E (single outer box): scalar box or rich box, absent as enum variant.
All 94 tests pass; strict Clippy pass. 680-byte bare record (+8),
40-byte scalar allocation; rare bulk allocation count restored to
175001, but scalar stream +7.06% [1.0137,1.1639]. Twelve randomized
blocks, same 100k synthetic probe and A/A. Reject universal E: neither
bare size nor scalar latency may be traded for rich benefits.

F retains D's optional scalar box and rare payload, with an inline
single present rating inside SparseRatings (empty/single/multiple)
and inline trivial owned fact access. No new public native bit
layout. Supported, missing, undecodable and present states preserved.
Typed enumeration includes missing/undecodable coverage; deserialization
checks private mask validity, duplicate ordinary Elo, value states and
canonical present-value shape. 96 tests, strict Clippy passed.
No allocation for missing/undecodable kinds or a single present
supplemental rating. Multiple values retain sorted sparse vector.
100k records, 15 randomized blocks, A/A2/D/F, same fact digest:
bare record 672 bytes; supplemental 48 bytes; bare bulk 67.2 MB and
one allocation; scalar bulk 72.0 MB and 100001 allocations; rare
bulk 84.6 MB and 175001 allocations (baseline 91.8 MB, 175001).
All 12 F confidence intervals below A. Paired improvements:
bare stream 15.81%, bulk 6.09%, scan 45.77%, clone 4.22%;
scalar 26.66%, 20.32%, 27.06%, 14.61%;
rare 21.74%, 18.01%, 14.35%, 14.13%. A/A median ratios near one.
This combines representation and inline changes, not a unique
causal attribution to either. Previous bare-stream flag for D is
not reproduced in the F study. F is the leading candidate, not
a final release approval. Full native qualification still mandatory.

Native SCID C/C2/D/F on official 1339-game fixture, same adapted
b4536d7 reader and borrowed/owned oracle as prior study. Same 1315
accepted and 24 explicit text rejections, exact per-field and source
provenance parity. 15 randomized blocks, same fixture hashes. F
borrowed -0.60% [0.9917,1.0037], zero allocations. Owned +0.83%
[0.9896,1.0465], 35485 allocations vs 39430 for C, requested bytes
37196958 vs 37544118. The official fixture does not show additional
allocation reduction from F relative to D; the improvement in
synthetic rare data must not be reported as a native SCID gain.
Full cross-driver borrowed-body transfer remains unimplemented.

Typed transfer errors 67f8305: common read::VisitError for header,
owned streaming and borrowed provenance visitors. Independent
source/destination error domains; native and sink failures preserve
delivered prefix and stop on first error. Owned provenance source
error is Infallible. 98 full-feature tests and strict Clippy passed.
No native adoption yet. Source and destination durable receipt
semantics remain an independent gate.

PlyByte private supplemental codec 164b455 (separate native branch)
adds explicit row version 3, P0LAB08 experiment, old row reads and
legacy prefix preserved. 26 native unit and 12 canonical integration
tests pass. Real 5k Reference database: bare record-facts unchanged,
scalar bytes -47.02%, rich supplemented -31.19%; seven of nine
native retrieval/page/count intervals below baseline. Bare retrieval
+1.89% inconclusive, rich retrieval -9.80% inconclusive. No physical
codec change in production. Extended row codec and stable hash domain
not yet complete. See ForcePly/plybyte experiment/private-supplement-codec
docs/qualification/private-supplement-codec.

Remaining gates: canonical generic ranking flags; complete native
adoption and borrowed-to-borrowed full-record conversion; private
extended and legacy codec independence, mutation digest, physical
tail integrity; CBVault allocation and all native A/A/B/C/D,
application/registry qualification, independent re-review and owner
approval; transfer repo before publication. Do not claim review-ready.
