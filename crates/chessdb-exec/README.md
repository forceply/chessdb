# ChessDB execution

Optional compiled metadata, board and annotation evaluation, replay
orchestration, bounded ranking and opening aggregation. Native drivers
choose individual algorithms; no dependency from the portable core to this
crate. No database engine or physical format is included.

For ChessDB 0.3, use the matching 0.3 core crate and GigaChess 0.5.1.
Native performance and downstream qualification are mandatory before adoption.
This crate is optional; it does not define a mandatory execution strategy.
