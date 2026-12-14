
from pathlib import Path
import sys
kind, repo = sys.argv[1:]
repo=Path(repo)
if kind == "plybyte":
    p=repo/"crates/plybyte-core/src/pgn.rs"
    s=p.read_text()
    start=s.index('    let n = match &s[bare.len()..] {')
    end=s.index('    (bare, n)',start)
    s=s[:start]+'    let n = chessdb::annotation::move_quality_nag(&s[bare.len()..]);\n'+s[end:]
    s+='''\n#[cfg(test)]
mod shared_symbol_adoption {
    use super::symbolic;
    #[test]
    fn exact_pgn_suffixes_and_invalid_tokens() {
        for (suffix, n) in [("!",1),("?",2),("!!",3),("??",4),("!?",5),("?!",6)] {
            let token=format!("e4{suffix}");
            assert_eq!(symbolic(&token), ("e4",Some(n)));
        }
        for token in ["e4!!!", "e4??!"] { assert_eq!(symbolic(token), ("e4",None)); }
        for token in ["e4", "e4$1", "e4！"] { assert_eq!(symbolic(token), (token,None)); }
    }
}
'''
    p.write_text(s)
elif kind == "cbvault":
    p=repo/"crates/cbvault-cli/src/annotations.rs"
    s=p.read_text()
    old='''        "!" => 1,
        "?" => 2,
        "!!" => 3,
        "??" => 4,
        "!?" => 5,
        "?!" => 6,
'''
    assert s.count(old)==1
    s=s.replace(old,'')
    marker='    Some(match symbol {'
    assert s.count(marker)==1
    s=s.replace(marker,'''    if let Some(n) = q::annotation::move_quality_nag(symbol) {
        return Some(n);
    }
    Some(match symbol {''')
    p.write_text(s)
else: raise ValueError(kind)
