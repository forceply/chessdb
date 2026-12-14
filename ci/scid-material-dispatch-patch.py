#!/usr/bin/env python3
"""Isolate typed material dispatch from the shared enum. No decoder changes."""
from pathlib import Path
import sys
p=Path(sys.argv[1])/"src/search.rs"
s=p.read_text()
for variant,args in (("false","false"),("true","view.row().chess960()")):
    marker=f'''            if let Some(kernel) = self.plan.shared.mainline_kernel() {{
                let mut state = None;
                codec::scan_query_boards_variant::<{variant}>('''
    assert s.count(marker)==1
    typed=f'''            if let Some(chessdb_exec::query::MainlineKernel::Material(kernel)) =
                self.plan.shared.mainline_kernel()
            {{
                let mut state = None;
                codec::scan_query_boards_variant::<{variant}>(
                    body()?,
                    &mut self.codec,
                    {args},
                    false,
                    cancel.0.map(|f| f as &dyn Fn() -> bool),
                    |event| match event {{
                        Event::Start {{ board, .. }} => {{
                            let mut st = kernel.state(board);
                            st.observe_board(board, 0);
                            state = Some(st);
                        }}
                        Event::Move {{ word, ply, depth: 0, board, before, .. }} => {{
                            if let Some(st) = &mut state && !st.done() {{
                                st.advance_move(before, word.word());
                                st.observe_board(board, ply);
                            }}
                        }}
                        _ => {{}}
                    }},
                ).map_err(decode_error)?;
                cancel.check()?;
                return Ok((state.ok_or(QueryError::Undecodable("SCID start"))?.found(), &[]));
            }}
'''
    s=s.replace(marker,typed+marker)
p.write_text(s)
