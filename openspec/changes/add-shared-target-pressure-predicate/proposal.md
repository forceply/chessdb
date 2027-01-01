# Add shared target-pressure predicate

## Why

CBVault contributor Tulio Vianna's attack/defence page is a position predicate, not a native ChessBase file-format fact. Sharing its documented geometric semantics allows SCID, PGN and PlyByte drivers to qualify the same functionality without independent matchers. The existing ChessDB search-extension policy assigns this to BoardAtom; no second chess rules or query model is needed.

## What changes

- Add a validated typed target-man attack/defence condition to the existing board expression.
- Support explicit ordinary direct geometric pressure and transparent-battery pressure, with minimum/exact force counts and additional arbitrary distinct men.
- Widen the existing canonical move window bounds to u32 and add explicit whole-record existence, preserving starting/final positions and avoiding a silent 65535 cutoff. Existing published versions remain unchanged. Adapt consumers in a separate coordinated minor migration; version the cursor binding and explicitly admit wide windows/capabilities.
- Implement the one shared allocation-free compiled-board evaluator in chessdb-exec using existing GigaChess geometry. No unsupported pruning or backend-specific index.
- Qualify independent predicate, replay and cursor/capability evidence before any driver opts in.

## Impact

ChessDB query contract, cursor wire, optional executor and conformance; later qualified registry-only driver adoption. No proprietary formats are read here. No CBVault release or dependent repin in this change. Original MIT contribution attribution retained.
