# Design

## Measurement
1,400 synthetic games of one random position each (few pawns, many pawns,
locked pawn pairs, one bishop each, mixed pieces, few men) were searched in
ChessBase 27 with a single box ticked. The resulting lists were compared with
candidate rules written in python-chess, and then with this crate.

| Box | Rule that reproduces ChessBase's list |
|---|---|
| Connected | two or more pawns, one per file, on files without a gap. "!": two or more pawns otherwise |
| Isolated | no own pawn on the neighbouring files, no enemy pawn on its own two or more ranks ahead |
| Backward | the front pawn of a file without enemy pawns; the front pawns of the neighbouring files, one at least, all ahead of it |
| Good bishop | enemy pawns on its colour > enemy pawns off it + 2 x own pawns on it |
| Bad bishop | enemy pawns off its colour > enemy pawns on it + 2 x own pawns off it |
| Blocked | some locked pawns, and one side has no other |
| Not blocked | no locked pawns, or both sides have more others than locked ones |
| Both / One wing | a pawn on files a-c and one on f-h, of either colour / not so |
| Tablebases | at most seven men, kings and pawns included |

## Colour differences not reproduced
A search must not answer differently because the board was turned round.
ChessBase does, and here one rule holds for both colours, White's for Isolated and Backward:

- Isolated: for Black, ChessBase also rules out a pawn with an enemy pawn
  directly in front.
- Backward: for Black, ChessBase also counts isolated pawns.
- Good / Bad bishop: ChessBase looks at White's bishop only; without one it
  supposes a light-squared bishop.
- Blocked: ChessBase leaves out a locked pawn on White's second rank, but not
  one on Black's.

- Ignore colours: ChessBase puts Black's pawns to White's test without turning
  the board round, so "ahead" means towards the eighth rank for them too. With
  that error added to the rules above, its counts are met exactly (below).

## Check on a real database
Pawn endings ("Reset") with Ignore colours in Mega Database 2027, 12,605,522
records. "Rules as measured" is a throwaway build with ChessBase's differences in
Blocked and Ignore colours put back in, the only ones these searches touch. Good
and Bad bishop and Black's own boxes were compared on the synthetic games only.

| Box | ChessBase 27 | Rules as measured | This change | Before |
|---|---:|---:|---:|---:|
| Connected (White) | 205,888 | 205,888 | 205,888 | 450,843 |
| One wing | 245,816 | 245,816 | 245,816 | 196,902 |
| Isolated (White) | 526,275 | 526,275 | 515,453 | 532,089 |
| Backward (White) | 323,931 | 323,931 | 300,596 | 368,615 |
| Blocked | 101,813 | 101,813 | 108,672 | refused |
| Not blocked | 513,217 | 513,217 | 513,924 | refused |

Pawn captures are mutual, so "neither can capture" needs both pawns checked.
ChessBase checks White's only.

## Execution
All rules are branch-light bitboard expressions without allocation. The
conservative bounds follow: Backward and both forms of Connected need two pawns,
a good or bad bishop needs an enemy pawn, Tablebases rejects a game that never
falls to seven men, and Blocked one whose pawns can never face each other.
