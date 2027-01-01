//! New whole-record attack workload. No historical throughput comparator exists.
#[path = "support/pressure_guard.rs"]
mod support;
use chessdb::{
    attack::{AttackForce, AttackGeometry, AttackPattern, ForceCount},
    query::*,
};
use chessdb_exec::query::ReplayPlan;
use gigachess::{Color, Role};
struct Caps;
impl Capabilities for Caps {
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
    fn board_atom(&self, _: &BoardAtom) -> bool {
        true
    }
    fn record_atom(&self, _: &RecordAtom) -> bool {
        true
    }
    fn variation_scope(&self, _: VariationScope) -> bool {
        true
    }
    fn whole_record(&self) -> bool {
        true
    }
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let geometry = match args[1].as_str() {
        "direct" => AttackGeometry::Direct,
        "battery" => AttackGeometry::TransparentBattery,
        _ => panic!("unknown case"),
    };
    let loops: usize = args[2].parse().unwrap();
    let force = AttackForce::new([0; 6], 1).unwrap();
    let attack = AttackPattern::new(
        Color::Black,
        Role::Knight,
        None,
        force,
        force,
        ForceCount::Minimum,
        geometry,
    )
    .unwrap();
    let query = Query::new(Expr::atom(RecordAtom::ExistsWholeRecord(
        WholePositionSearch::new(
            Expr::atom(BoardAtom::Attack(attack)),
            VariationScope::AllVariations,
        )
        .unwrap(),
    )))
    .with_projection(Projection::AllWitnesses);
    let plan = ReplayPlan::new(&query, &Caps).unwrap();
    support::run(&plan, &support::corpus(), loops, "branches");
}
