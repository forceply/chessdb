use chessdb::annotation::{Criterion, Inventory, Predicate, Scope};
use chessdb::query::{Expr, MetadataAtom, PlayerSide, Query, RatingKind, RecordAtom};

fn main() -> chessdb::query::Result<()> {
    let rating = Expr::atom(RecordAtom::Metadata(MetadataAtom::Rating {
        side: PlayerSide::White,
        kind: RatingKind::ELO,
        min: Some(2400),
        max: None,
    }));
    let comment = Expr::atom(RecordAtom::Annotation(Predicate::new(
        Scope::Any,
        Criterion::WholeWord("sacrifice".into()),
    )));
    let query = Query::new(rating.and(comment)).with_annotation_inventory(Inventory::StoredLogical);
    query.validate()?;
    println!("{query:#?}");
    Ok(())
}
