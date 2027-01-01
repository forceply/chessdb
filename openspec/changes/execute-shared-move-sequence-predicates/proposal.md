# Execute shared move sequence predicates

## Why

The already published events.rs has borrowed MoveEventRef, EventDemand, SequenceShape, SequenceMode, limits and branch-safe SequenceWitnessRef but no executable record predicate. Native CBVault manoeuvres implement a substantial typed sequence feature that other drivers should not reimplement independently.

## What changes

Design only in this proposal. Extend the existing event/sequence contracts to typed move constraints and a record-level sequence atom, with a bounded shared matcher; no change to the existing attack proposal or forced driver support. Preserve native original contribution and explicitly qualify semantic migration.

## Impact

ChessDB, chessdb-exec, conformance then driver capabilities, independent verified package release. More complex absent-step and tactical motifs require explicit semantics/qualification, not approximations.
