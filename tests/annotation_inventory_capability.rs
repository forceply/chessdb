//! Independent contract-only capability coverage, including multiple inventories.
use chessdb::{
    annotation::{Criterion, Inventory, Predicate, Scope},
    metadata::Field,
    query::*,
};

struct Driver;
impl Capabilities for Driver {
    fn field(&self, _: Field) -> bool {
        true
    }
    fn eligibility(&self, _: Eligibility) -> bool {
        true
    }
    fn sort(&self, _: Sort) -> bool {
        true
    }
    fn projection(&self, _: Projection) -> bool {
        true
    }
    fn record_atom(&self, a: &RecordAtom) -> bool {
        matches!(a, RecordAtom::Annotation(_))
    }
    fn annotation_inventory(&self) -> Inventory {
        Inventory::NativeSource
    }
    fn annotation(&self, _: &Predicate) -> bool {
        true
    }
    fn supports_annotation_inventory(&self, p: &Predicate, i: Inventory) -> bool {
        let restricted = Predicate::new(Scope::Any, Criterion::Any);
        match i {
            Inventory::NativeSource => p != &restricted,
            Inventory::StoredLogical => true,
            Inventory::Unspecified => false,
        }
    }
}
#[test]
fn explicit_inventory_is_predicate_specific_even_in_unreachable_branches() {
    let denied = Expr::atom(RecordAtom::Annotation(Predicate::new(
        Scope::Any,
        Criterion::Any,
    )));
    for expr in [
        denied.clone(),
        denied.clone().negate(),
        Expr::All(vec![Expr::False, denied.clone()]),
        Expr::Any(vec![Expr::True, denied.clone()]),
    ] {
        let q = Query::new(expr);
        assert_eq!(validate_capabilities(&q, &Driver), Ok(()));
        assert_eq!(
            validate_capabilities(
                &q.clone().with_annotation_inventory(Inventory::NativeSource),
                &Driver
            ),
            Err(QueryError::Unsupported("required annotation inventory"))
        );
        assert_eq!(
            validate_capabilities(
                &q.with_annotation_inventory(Inventory::StoredLogical),
                &Driver
            ),
            Ok(())
        );
    }
}

#[test]
fn mixed_predicates_validate_each_inventory_leaf() {
    let allowed = Expr::atom(RecordAtom::Annotation(Predicate::new(
        Scope::Any,
        Criterion::Symbol(1),
    )));
    let denied = Expr::atom(RecordAtom::Annotation(Predicate::new(
        Scope::Any,
        Criterion::Any,
    )));
    assert_eq!(
        validate_capabilities(
            &Query::new(allowed.clone()).with_annotation_inventory(Inventory::NativeSource),
            &Driver
        ),
        Ok(())
    );
    for expr in [allowed.clone().and(denied.clone()), allowed.or(denied)] {
        assert_eq!(
            validate_capabilities(
                &Query::new(expr.clone()).with_annotation_inventory(Inventory::NativeSource),
                &Driver
            ),
            Err(QueryError::Unsupported("required annotation inventory"))
        );
        assert_eq!(
            validate_capabilities(
                &Query::new(expr).with_annotation_inventory(Inventory::StoredLogical),
                &Driver
            ),
            Ok(())
        );
    }
}
