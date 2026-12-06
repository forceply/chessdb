use chessdb::annotation::{Criterion, Inventory, Predicate, Scope};
use chessdb::query::{Expr, MetadataAtom, NumberField, Query, RecordAtom};

fn main() -> chessdb::query::Result<()> {
    let rating = Expr::atom(RecordAtom::Metadata(MetadataAtom::Number {
        field: NumberField::WhiteElo,
        min: Some(2400),
        max: None,
    }));
    let comment = Expr::atom(RecordAtom::Annotation(Predicate {
        scope: Scope::Any,
        criterion: Criterion::WholeWord("sacrifice".into()),
    }));
    let query = Query::new(rating.and(comment)).with_annotation_inventory(Inventory::StoredLogical);
    query.validate()?;
    println!("{query:#?}");
    Ok(())
}
