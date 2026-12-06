## Why
Independent architectural review and owner decision to prioritize clean
pre-1.0 contracts over compatibility. ChessDB must not duplicate chess
facts or silently accept unsupported native operations.

## What Changes
Replace duplicate move effects with GigaChess MoveEvent; add double-check
demand, explicit query capability validation, minimal static session,
extensible annotations, v2 cursor binding and canonical public identity
cleanup. Remove obsolete contracts rather than retain shims.

## Capabilities
### New Capabilities
- `canonical-v02-contracts`: coherent native typed query and evidence APIs.

### Modified Capabilities
None until final integration and review.

## Impact
Breaking pre-1.0 version 0.2.0. Previous registry versions remain immutable.
No publication or physical database changes authorized.
