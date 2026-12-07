use chessdb::query::*;
use std::mem::size_of as sz;
fn main() {
 println!("MetadataAtom={} PositionSearch={} RecordAtom={} Expr<RecordAtom>={} Query={} Cursor={} PageRequest={} PageCollector={} ExplorerCollector={}",sz::<MetadataAtom>(),sz::<PositionSearch>(),sz::<RecordAtom>(),sz::<Expr<RecordAtom>>(),sz::<Query>(),sz::<Cursor>(),sz::<PageRequest>(),sz::<PageCollector<'_>>(),sz::<ExplorerCollector<'_>>());
}
