# Driver-local observer error contract checkpoint

Issue #4 and current #48/#14 comments reread. Exact shared candidate 827672554c46df2da1b967b107f2c70c6e13e6f3 unchanged; previous platform 9/9 and actual native consumer 25K/100K evidence preserved. Agent 1 explicitly retains 471b176b diagnostic only; no upstream dependency promotion. Agent 3 bounded V7 build/mutation work remains independent.

## Targeted missing correctness coverage

Valid-corpus native observer parity does not establish reached-corruption, early-stop and cancellation behavior. Review of actual coordinator 6be49702558bf1684db7be1684b02428dc7dc5e1: SharedWalk obtains next word, observes current endpoint, returns on decided/line_exhausted before applying outgoing move; only reached words checked by board replay. Borrowed native decoder enforces word-count framing before entering inner observer. New local adapter must preserve this distinction, not implicitly require full-record validation or grant permission to ignore reached errors.

Added driver-local-observer-error-contract.rs, exact adapter from ca3332f, injected into disposable pinned PlyByte source, exact shared additive 0c993c1. Tests compare existing and selective inner replay on root matches, reached illegal word, illegal word following a decided e4 match, illegal word before required later target, negated match, empty stream, ordinary two-move line, nonmatching shorter line, explicit null and custom start fallback. Compare visited position counts, final shared truth, and reached error representation. Deterministic cancellation at root, subsequent move observation and terminal return must not succeed; odd tail rejected in selective entry. No full-validation bypass; these are prefix semantics, not certification. Local formatting verified. No test success claimed until hosted result.

Harness commit b13a57df6faeadb7fef8270d2dc3eadd22d2e434 on existing research/event-spi-native-regression, run 49364258543. Only test job; previous driver-local timing workflow now manual-only on follow-up revision to avoid duplicate dispatch. Exact old benchmark run 49363170349 remains in progress, completed its independent builds and native lib tests, producing shared physical fixtures. No production driver edits and no new candidate revision.

## Remaining runs at checkpoint
- 49363170349 driver-local policy: rich fixture production.
- 49361544912 native ScidVault material typed dispatch: both 100K and 1M reached paired benchmark.
- 49361886886 complete million ordered ID parity: physical corpus production.
- 49364258543 actual driver-local error contract: executing.

No newly accepted timing result from these jobs. Preserve exact scopes; final selection after outcomes, coordinator and independent acceptance. No more broad experiments or duplicate runs. Publication HOLD.
