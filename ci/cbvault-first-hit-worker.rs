//! Identical first-occurrence explorer worker for all three arms.
#![allow(missing_docs)]
use cbvault::bridge::Database;
use cbvault::query::{NativeQuerySession, contracts as q};
use gigachess::{Board, Move, Square};
use std::{io::Write, time::Instant};

fn main() {
    let a: Vec<_> = std::env::args().collect();
    let db = Database::open(&a[1]).unwrap();
    let session = NativeQuerySession::new(&db).unwrap();
    let cancel = q::Cancellation::default();
    let mut board = Board::startpos();
    let moves: &[(&str, &str)] = match a[2].as_str() {
        "root" => &[],
        "e4" => &[("e2", "e4")],
        "sicilian" | "rated" => &[("e2", "e4"), ("c7", "c5"), ("g1", "f3"), ("d7", "d6")],
        _ => panic!("unknown scenario"),
    };
    for (f, t) in moves {
        board
            .play(Move::new(
                Square::from_alg(f).unwrap(),
                Square::from_alg(t).unwrap(),
                None,
            ))
            .unwrap();
    }
    let target = q::ExactPosition::from_board(&board);
    let selection = q::Query::new(if a[2] == "rated" {
        q::Expr::atom(q::RecordAtom::Metadata(q::MetadataAtom::Rating {
            side: q::PlayerSide::White,
            kind: q::RatingKind::ELO,
            min: Some(2400),
            max: None,
        }))
    } else {
        q::Expr::True
    });
    let begin = Instant::now();
    let prepared = session
        .prepare_opening(
            &selection,
            &target,
            chessdb::read::OpeningPreparationLimits::default(),
            cancel,
        )
        .unwrap();
    let prepare_ns = begin.elapsed().as_nanos();
    let begin = Instant::now();
    let count = session.prepared_opening_count(&prepared, cancel).unwrap();
    let stats = session
        .prepared_opening_statistics(&prepared, cancel)
        .unwrap();
    let query = selection.clone().with_sort(q::Sort::WhiteEloDescending);
    let request = q::PageRequest::new(25).unwrap().with_total();
    let rows = session
        .prepared_opening_rows(&prepared, &query, &target, &request, cancel)
        .unwrap();
    let next = rows.page.next.clone().map(|c| {
        session
            .prepared_opening_rows(
                &prepared,
                &query,
                &target,
                &q::PageRequest::new(25).unwrap().after(c),
                cancel,
            )
            .unwrap()
    });
    let reuse_ns = begin.elapsed().as_nanos();
    assert_eq!(count, stats.total);
    let begin = Instant::now();
    let ordinary_count = session.opening_count(&selection, &target, cancel).unwrap();
    let ordinary_stats = session
        .opening_statistics(&selection, &target, cancel)
        .unwrap();
    let ordinary_rows = session
        .opening_rows(&query, &target, &request, cancel)
        .unwrap();
    let ordinary_ns = begin.elapsed().as_nanos();
    assert_eq!(ordinary_count, count);
    assert_eq!(ordinary_stats, stats);
    assert_eq!(ordinary_rows, rows);
    if let Some(path) = a.get(3) {
        let mut f = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
        for r in prepared.rows_slice() {
            writeln!(f, "{} {} {:?}", r.id.0, r.ply, r.next).unwrap();
        }
        writeln!(
            f,
            "stats {:?}\nrows {:?}\nnext {:?}",
            stats.continuations,
            rows.rows,
            next.as_ref().map(|n| &n.rows)
        )
        .unwrap();
        f.flush().unwrap();
    }
    println!(
        "{{\"prepare_ns\":{},\"reuse_ns\":{},\"ordinary_ns\":{},\"count\":{}}}",
        prepare_ns, reuse_ns, ordinary_ns, count
    );
}
