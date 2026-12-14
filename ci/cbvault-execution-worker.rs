//! Same source for published CBVault with registry ChessDB and path-patched candidate.
#![allow(missing_docs)]
use cbvault::bridge::{Database, SearchContext};
use cbvault::query::{NativeQuerySession, contracts as q, parse_fragment};
use chessdb::annotation::{Criterion, Predicate, Scope};
use chessdb::{GameId, MoveNumbering};
use gigachess::{Board, Move, Square};
use std::{io::Write, time::Instant};

fn exact(moves: &[(&str, &str)]) -> q::Expr<q::BoardAtom> {
    let mut board = Board::startpos();
    for (from, to) in moves {
        board
            .play(Move::new(
                Square::from_alg(from).unwrap(),
                Square::from_alg(to).unwrap(),
                None,
            ))
            .unwrap();
    }
    q::Expr::atom(q::BoardAtom::Exact(q::ExactPosition::from_board(&board)))
}
fn exists(
    board: q::Expr<q::BoardAtom>,
    last: u16,
    length: u16,
    scope: q::VariationScope,
) -> q::Expr<q::RecordAtom> {
    q::Expr::atom(q::RecordAtom::Exists(
        q::PositionSearch::new(
            board,
            q::Window::new(1, last, length, MoveNumbering::Relative, scope).unwrap(),
        )
        .unwrap(),
    ))
}
fn main() {
    let a: Vec<_> = std::env::args().collect();
    let db = Database::open(&a[1]).unwrap();
    let session = NativeQuerySession::new(&db).unwrap();
    let ctx = SearchContext::new(4).unwrap();
    let cancel = q::Cancellation::default();
    let e4 = exact(&[("e2", "e4")]);
    let d4 = exact(&[("d2", "d4")]);
    let nf3 = exact(&[("g1", "f3")]);
    let late = exact(&[("e2", "e4"), ("c7", "c5"), ("g1", "f3"), ("d7", "d6")]);
    let main = q::VariationScope::Mainline;
    let all = q::VariationScope::AllVariations;
    let membership = |b| exists(b, 500, 1, main);
    let rating = q::Expr::atom(q::RecordAtom::Metadata(q::MetadataAtom::Rating {
        side: q::PlayerSide::White,
        kind: q::RatingKind::ELO,
        min: Some(2200),
        max: None,
    }));
    let fragment = q::Expr::atom(q::BoardAtom::Fragment(q::FragmentCondition::new(
        parse_fragment("Nf3").unwrap(),
    )));
    let mut mirror = q::FragmentCondition::new(parse_fragment("Bh7").unwrap());
    mirror.alternatives = parse_fragment("Nf5 Ng5").unwrap();
    mirror.exclude = parse_fragment("pg6").unwrap();
    mirror.mirror_horizontal = true;
    mirror.mirror_vertical = true;
    let mut material = q::MaterialCondition::default();
    material.white.queens = Some(q::Count::exactly(0));
    material.black.queens = Some(q::Count::exactly(0));
    let material = q::Expr::atom(q::BoardAtom::Material(material));
    let expr = match a[2].as_str() {
        "root" => membership(exact(&[])),
        "opening" => membership(e4.clone()),
        "late" => membership(late.clone()),
        "boolean" => membership(e4.clone()).or(membership(d4).and(membership(nf3).negate())),
        "window" => exists(e4.clone(), 4, 1, main),
        "metadata" => rating.and(membership(late)),
        "material" => membership(material.clone()),
        "fragment" => membership(fragment.clone()),
        "combined" => membership(fragment.and(material)),
        "mirror" => exists(q::Expr::atom(q::BoardAtom::Fragment(mirror)), 500, 2, main),
        "variation" => exists(e4.clone(), 500, 1, all),
        "annotation" => q::Expr::atom(q::RecordAtom::Annotation(Predicate::new(
            Scope::Any,
            Criterion::Any,
        )))
        .and(membership(e4)),
        _ => panic!("unknown workload"),
    };
    let query = q::Query::new(expr);
    let compile_start = Instant::now();
    let _plan = chessdb_exec::query::ReplayPlan::new(&query, &session.capabilities()).unwrap();
    let compile_ns = compile_start.elapsed().as_nanos();
    let t = Instant::now();
    let (ids, d) = session
        .search_range_u32(&query, &ctx, 1, db.records(), None, cancel)
        .unwrap();
    let elapsed_ns = t.elapsed().as_nanos();
    assert_eq!(ids.len() as u64, d.matches);
    assert!(ids.windows(2).all(|w| w[0] < w[1]));
    let digest = ids.iter().fold(0xcbf29ce484222325u64, |h, &id| {
        (h ^ u64::from(id)).wrapping_mul(0x100000001b3)
    });
    if let Some(path) = a.get(3) {
        let mut file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
        for &id in &ids {
            file.write_all(&id.to_le_bytes()).unwrap();
        }
        file.flush().unwrap();
        assert_eq!(session.count(&query, cancel).unwrap(), d.matches);
        let page = session
            .page(
                &query,
                &q::PageRequest::new(25).unwrap().with_total(),
                cancel,
            )
            .unwrap();
        assert_eq!(page.exact_total, Some(d.matches));
        assert_eq!(
            page.ids.iter().map(|id| id.0 as u32).collect::<Vec<_>>(),
            ids.iter().take(25).copied().collect::<Vec<_>>()
        );
        if let Some(cursor) = page.next {
            let next = session
                .page(
                    &query,
                    &q::PageRequest::new(25).unwrap().after(cursor),
                    cancel,
                )
                .unwrap();
            assert_eq!(
                next.ids.iter().map(|id| id.0 as u32).collect::<Vec<_>>(),
                ids.iter().skip(25).take(25).copied().collect::<Vec<_>>()
            );
        }
        let mut evidence =
            std::io::BufWriter::new(std::fs::File::create(format!("{path}.witnesses")).unwrap());
        for projection in [
            q::Projection::FirstWitnessPerClause,
            q::Projection::AllWitnesses,
        ] {
            let q = query.clone().with_projection(projection);
            for &id in ids.iter().take(8) {
                let w = session
                    .record_witnesses(GameId(u64::from(id)), &q, cancel)
                    .unwrap()
                    .unwrap();
                writeln!(evidence, "{projection:?} {id} {w:?}").unwrap();
            }
        }
        evidence.flush().unwrap();
    }
    println!(
        "{{\"elapsed_ns\":{},\"compile_ns\":{},\"matches\":{},\"digest\":\"{:016x}\",\"eligible_headers\":{},\"header_accepted\":{},\"header_rejected\":{},\"summary_decided\":{},\"replayed_records\":{}}}",
        elapsed_ns,
        compile_ns,
        d.matches,
        digest,
        d.eligible_headers,
        d.header_accepted,
        d.header_rejected,
        d.summary_decided,
        d.replayed_records
    );
}
