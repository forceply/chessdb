//! Identical finite-query benchmark source for published baseline and candidate.
#[path = "support/pressure_guard.rs"]
mod support;
use chessdb::{MoveNumbering, query::*};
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
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = &args[1];
    let loops: usize = args[2].parse().unwrap();
    let (expr, scope, length, projection) = match mode.as_str() {
        "specialized" => (
            Expr::atom(BoardAtom::Fragment(FragmentCondition::new(
                chessdb::parse::parse_fragment("Nf3 pe5").unwrap(),
            ))),
            VariationScope::Mainline,
            1,
            Projection::Ids,
        ),
        "generic" => (
            Expr::atom(BoardAtom::RoleCount {
                color: Color::White,
                role: Role::Queen,
                min: 0,
                max: 0,
            })
            .and(Expr::atom(BoardAtom::RoleCount {
                color: Color::Black,
                role: Role::Pawn,
                min: 7,
                max: 8,
            })),
            VariationScope::Mainline,
            1,
            Projection::Ids,
        ),
        "branches" => (
            Expr::atom(BoardAtom::RoleCount {
                color: Color::White,
                role: Role::Knight,
                min: 2,
                max: 2,
            })
            .and(Expr::atom(BoardAtom::RoleCount {
                color: Color::Black,
                role: Role::Pawn,
                min: 7,
                max: 8,
            })),
            VariationScope::AllVariations,
            2,
            Projection::AllWitnesses,
        ),
        _ => panic!("unknown case"),
    };
    let window = Window::new(1, 40, length, MoveNumbering::Relative, scope).unwrap();
    let query = Query::new(Expr::atom(RecordAtom::Exists(
        PositionSearch::new(expr, window).unwrap(),
    )))
    .with_projection(projection);
    let plan = ReplayPlan::new(&query, &Caps).unwrap();
    support::run(&plan, &support::corpus(), loops, mode);
}
