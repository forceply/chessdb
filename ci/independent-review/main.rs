use chessdb::annotation::{Criterion, Inventory, Predicate, Scope};
use chessdb::query::{Capabilities, Eligibility, Expr, Field, Projection, Query, RecordAtom, Sort, validate_capabilities};

struct PartialInventory;

impl Capabilities for PartialInventory {
    fn annotation_inventory(&self) -> Inventory { Inventory::NativeSource }
    fn annotation(&self, _: &Predicate) -> bool { true }
    fn supports_annotation_inventory(&self, _: &Predicate, _: Inventory) -> bool { false }
    fn field(&self, _: Field) -> bool { false }
    fn eligibility(&self, scope: Eligibility) -> bool { scope == Eligibility::Games }
    fn sort(&self, sort: Sort) -> bool { sort == Sort::Id }
    fn record_atom(&self, atom: &RecordAtom) -> bool { matches!(atom, RecordAtom::Annotation(_)) }
    fn projection(&self, projection: Projection) -> bool { projection == Projection::Ids }
}

fn main() {
    let predicate = Predicate::new(Scope::Any, Criterion::Any);
    let atom = Expr::atom(RecordAtom::Annotation(predicate.clone()));
    for expr in [atom.clone(), atom.negate()] {
        let query = Query::new(expr).with_eligibility(Eligibility::Games)
            .with_annotation_inventory(Inventory::NativeSource);
        assert!(!PartialInventory.supports_annotation_inventory(&predicate, Inventory::NativeSource));
        let result = validate_capabilities(&query, &PartialInventory);
        println!("predicate inventory denied, validator returned {result:?}");
        assert!(result.is_ok(), "candidate defect no longer reproduces, reassess review");
    }
}
