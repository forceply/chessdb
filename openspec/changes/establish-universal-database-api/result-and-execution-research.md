# Result fidelity and performance-first execution boundaries

Status: experimental, not an API freeze or release acceptance.

## Evidence

FIDE Laws of Chess 8.7 distinguishes 1-0, 0-1, half-half and unplayed
+/-, -/+, -/-. See https://handbook.fide.com/chapter/E012023 .
Current tie-break rules distinguish unplayed-round categories, including
requested byes and forfeit losses:
https://handbook.fide.com/chapter/TieBreakRegulations032026 .
A pairing-allocated bye is not a two-sided game.

PGN standard sections 8.1.1.7, 8.2.6, 9.8.1 define four result markers.
The asterisk includes unknown, ongoing and abandoned; Termination is
supplemental, and administrative forfeit does not prove zero play.
See https://github.com/mliebelt/pgn-spec-commented/blob/main/pgn-specification.md .

CBVault 73657a0, cbvault-format/src/game/fields.rs and
twocbh/header.rs: codes 0/1/2 ordinary black/draw/white, 3 line,
4/5/6 black/draw/white by forfeit, 7 both lost. Unknown code remains
undecodable. Code 7 is named BothLost, not documented specifically as
both lost by forfeit. Do not infer the award method from it. The current
score projection collapses forfeit variants and keeps raw provenance.
That is insufficient for typed fidelity; a separate detail is needed.
Code 3 is an analysis/unfinished-line marker; it does not prove ongoing
tournament play.

SCID source src/common.h defines four result codes (0 none, 1 white,
2 black, 3 draw). The native result field does not carry an equivalent
forfeit distinction. No inference from missing names, zero plies, or PGN
comments. Raw/native extension information may provide more evidence.

## Proposed independently usable primitives

- One authoritative Score fact. Add separately optional AwardMethod
  (NonForfeit, Forfeit), retaining missing, unsupported and undecodable.
  ScoreFacts is a transient projection, not a second owned result.
- Do not infer participation from award method. Played, unplayed and
  unknown participation and termination may deserve separate facts after
  more source evidence. Audit whether Unfinished belongs in score or
  a status field; do not silently change qualified semantics.
- A bye is a tournament-round outcome, often without opponent or colour.
  Preserve it only in an appropriate non-playable or tournament exchange
  contract if a source supplies it. Defer tournament pairings/standings/
  scoring systems. Never synthesize an initial-position occurrence.
- Explicitly unplayed records must not inflate opening statistics or
  position counts. Existing score-only historical records must not be
  rejected merely because recorded plies are zero.
- Native record conversion should preserve portable known result details
  plus original source provenance; if a destination cannot represent
  them, reject strict conversion or report an explicit loss. No implicit
  PGN extension or storage-format rewrite.
- Do not yet require an AwardMethod query atom, new stored column, or
  per-record wrapper. Qualify the projection independently first.

## Execution policy

The durable common layer is semantic types, facts, validated query
vocabulary where justified, borrowed logical exchange, and independently
usable matching/validation primitives. Drivers own scan, index, replay
selection, native query compilation, batching, parallelism, cursor state
and storage. Generic evaluation is optional reference/fallback; its
execution must not be compulsory. A profile is only retained when its
semantic contract is useful and native qualification demonstrates parity
without detectable performance regression. An unqualified universal
profile can be deferred; specialized native APIs remain first-class.
This is not approval for a performance tolerance.

CBVault diagnostic 47943336384 rejected the proposed no-inline boundary:
standard modern full worker +2.93% (CI +0.93..+4.27%), isolated decoder
-3.04% (CI -3.28..-2.79%). The classic isolated probe also worsened.
Do not adopt the change. Root cause not proven. This is a codegen-context
diagnostic, not full performance closure.

ChessDB f8f7e81 extracts a small compiled calendar matcher and avoids
recalculating query bounds per record. 33,150 independent Gregorian
oracle cases pass, as do common tests. CBVault 6d96024 compares that
single dependency change against 73657a0 using hosted same-runner
paired native workloads (47945886758). Do not accept until results and
historical qualified baseline comparisons are available.
