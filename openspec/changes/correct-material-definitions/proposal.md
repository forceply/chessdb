# Measured definitions for the Material boxes

## Why
`MaterialCondition` mirrors the "Material" page of ChessBase's search dialog, but
three of its boxes were refused (Tablebases, Blocked, Not blocked) and six more
followed a reading of the help that ChessBase does not share: Connected,
Isolated, Backward, Good and Bad bishop, Both and One wing. The meanings were
settled by ticking each box in ChessBase 27 over 1,400 synthetic positions and
comparing the complete result lists. The rules found reproduce every list.

## What Changes
- Tablebases, Blocked and Not blocked are answered instead of refused.
- Connected, Isolated, Backward, the bishop boxes and the wing boxes change
  their meaning to the measured one.
- Blocked together with Not blocked is invalid.
- `material::TABLEBASE_MEN` names the seven men of the Tablebases box.

Every rule is the same for both colours. ChessBase treats the colours
differently in five places; those are recorded in the design, not reproduced.

## Capabilities
- Modified: standalone-query-foundation

## Impact
**Breaking** for searches with these boxes: the results change. Counts, Doubled,
Passed, Opposite, Even, Symmetric, Difference and Total are untouched. No type
or signature changes. Drivers need no code; their documentation does.
