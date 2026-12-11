## Why

The qualified explorer APIs already separate exact continuation statistics, count-only queries and ranked pages. Repeated ranked requests for the same immutable selection and target may nevertheless repeat native position lookup or checked replay. A consumer needs an explicit optional prepared result that can be reused without requiring a persistent index or changing the costs of ordinary requests.

## What changes

- Propose a new optional prepared-opening capability; retain existing OpeningCount, OpeningStatistics, OpeningRows and OpeningExplorer contracts unchanged.
- Bind prepared membership to the canonical selection (sort normalized to Id), exact target, source and snapshot/generation. Reuse canonical ExplorerRow, ExplorerStats, OpeningStatistics, OpeningRows, SortKey and PageRequest/Cursor.
- Provide explicit retained and working resource limits, cancellation, complete-or-error construction, and independent count/statistics/page operations. Do not evaluate unrelated rank/aggregate fields during membership preparation.
- Allow native postings, borrowed moves, certified replay or another equivalent execution; no backend dependency, universal storage layout, mandatory cache or new encoding.
- Evaluate an owned transferable result across read scopes versus a scoped borrowed result. The public signature is provisional until cross-driver qualification and review.

## Impact

ChessDB core/read/profile and optional chessdb-exec helpers; ScidVault, PlyByte and CBVault opt in independently after qualification. No migration or breaking change to existing APIs; no requirement that a backend advertise the new capability. No hidden full scan on first unprepared page, automatic preparation or caching, variation-aware expansion, write support or release in this proposal.

## Evidence and gates

Current contract 858e2bc8e038c82f2a4796690b0593611427ae9a; qualified prior implementations PlyByte a3cc8acf6d9239f105ec2300eb8a36078bbba0e9 and CBVault 9a11eed03b600be7dd110165fa478233064dbb4e. ScidVault's frozen dependency ceba817d82c8b5b15bfef8b033f418e3141cc4a5 is not upgraded. Isolated prototype cc90f43f3737973cf3bf939ad2acd8d1a7e9e07e; interactive diagnostic 9ef3e27cf2aef126f4e6bef62ee106105808eecc; hosted runs 48782659958 and 48782658989. These are evidence-generating experiments, not a performance acceptance claim. Adopt only after matched output, independent oracle, resource and unprepared-regression gates.
