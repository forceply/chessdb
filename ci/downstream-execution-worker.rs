//! Same public API and physical fixture for every independently compiled arm.
use chessdb::{
    MoveNumbering,
    query::{self as q, QueryPages, QueryWitnesses},
    read::{
        Database, OpeningCount, OpeningRows, OpeningStatistics, PreparedOpening,
        PreparedOpeningExplorer, SearchCount,
    },
    record::Cancel,
};
use gigachess::{Board, Move, Square};
use serde_json::{Value, json};
use std::{io::BufReader, path::Path, time::Instant};
fn exact(moves: &[(&str, &str)]) -> q::ExactPosition {
    let mut b = Board::startpos();
    for (f, t) in moves {
        b.play(Move::new(
            Square::from_alg(f).unwrap(),
            Square::from_alg(t).unwrap(),
            None,
        ))
        .unwrap();
    }
    q::ExactPosition::from_board(&b)
}
fn exists(atom: q::BoardAtom, length: u16) -> q::Expr<q::RecordAtom> {
    q::Expr::atom(q::RecordAtom::Exists(
        q::PositionSearch::new(
            q::Expr::atom(atom),
            q::Window::new(
                1,
                u16::MAX,
                length,
                MoveNumbering::Relative,
                q::VariationScope::Mainline,
            )
            .unwrap(),
        )
        .unwrap(),
    ))
}
fn query(case: &str) -> q::Query {
    let e4 = exists(q::BoardAtom::Exact(exact(&[("e2", "e4")])), 1);
    let late = exists(
        q::BoardAtom::Exact(exact(&[
            ("e2", "e4"),
            ("c7", "c5"),
            ("g1", "f3"),
            ("d7", "d6"),
        ])),
        1,
    );
    let d4 = exists(q::BoardAtom::Exact(exact(&[("d2", "d4")])), 1);
    let nf3 = exists(q::BoardAtom::Exact(exact(&[("g1", "f3")])), 1);
    let rating = q::Expr::atom(q::RecordAtom::Metadata(q::MetadataAtom::Rating {
        side: q::PlayerSide::White,
        kind: q::RatingKind::ELO,
        min: Some(2200),
        max: None,
    }));
    let frag = |s| chessdb::parse::parse_fragment(s).unwrap();
    let mut mirror = q::FragmentCondition::new(frag("Bh7"));
    mirror.alternatives = frag("Nf5 Ng5");
    mirror.exclude = frag("pg6");
    mirror.mirror_horizontal = true;
    mirror.mirror_vertical = true;
    let mut material = q::MaterialCondition::default();
    material.white.queens = Some(q::Count::exactly(0));
    material.black.queens = Some(q::Count::exactly(0));
    q::Query::new(match case {
        "all" => q::Expr::True,
        "root" => exists(q::BoardAtom::Exact(exact(&[])), 1),
        "e4" => e4,
        "sicilian" => late,
        "boolean" => e4.or(d4.and(nf3.negate())),
        "rated" => rating.and(late),
        "material" => exists(q::BoardAtom::Material(material), 1),
        "fragment" => exists(
            q::BoardAtom::Fragment(q::FragmentCondition::new(frag("Nf3"))),
            1,
        ),
        "mirror" => exists(q::BoardAtom::Fragment(mirror), 2),
        _ => panic!("unknown query"),
    })
}
fn run<D, P>(db: &D, offset: u64, case: &str, audit: bool) -> Value
where
    D: Database + 'static,
    P: PreparedOpening + Send + Sync + 'static,
    for<'a> D::Session<'a>:
        QueryPages + QueryWitnesses + SearchCount + PreparedOpeningExplorer<Prepared = P>,
{
    let cancel = Cancel::default();
    let c = q::Cancellation::default();
    if case == "explorer" {
        let target = exact(&[("e2", "e4"), ("c7", "c5"), ("g1", "f3"), ("d7", "d6")]);
        let sel = q::Query::new(q::Expr::True);
        let order = sel.clone().with_sort(q::Sort::WhiteEloDescending);
        let req = q::PageRequest::new(25).unwrap().with_total();
        let now = Instant::now();
        let handle = db
            .read(&cancel, |s| {
                s.prepare_opening(&sel, &target, Default::default())
            })
            .unwrap();
        let prep = now.elapsed().as_nanos();
        let now = Instant::now();
        let (count, stats, rows) = db
            .read(&cancel, |s| {
                Ok((
                    s.prepared_opening_count(&handle)?,
                    s.prepared_opening_statistics(&handle)?,
                    s.prepared_opening_rows(&handle, &order, &target, &req)?,
                ))
            })
            .unwrap();
        let reuse = now.elapsed().as_nanos();
        assert_eq!(count, stats.total);
        if audit {
            let ordinary = db
                .read(&cancel, |s| {
                    Ok((
                        s.opening_count(&sel, &target)?,
                        s.opening_statistics(&sel, &target)?,
                        s.opening_rows(&order, &target, &req)?,
                    ))
                })
                .unwrap();
            assert_eq!(ordinary, (count, stats.clone(), rows.clone()));
        }
        return json!({"elapsed_ns":prep+reuse,"prepare_ns":prep,"reuse_ns":reuse,"retained_bytes":handle.retained_bytes(),"signature":json!([count,format!("{:?}",stats.continuations),rows.rows.iter().map(|r|(r.id.0+offset,r.ply,r.next)).collect::<Vec<_>>()])});
    }
    let query = query(case);
    let (page, ns) = db
        .read(&cancel, |s| {
            let start = Instant::now();
            let page = s.page(&query, &q::PageRequest::new(25).unwrap().with_total(), c)?;
            Ok((page, start.elapsed().as_nanos()))
        })
        .unwrap();
    let count = page.exact_total.unwrap();
    let ids = page.ids.iter().map(|id| id.0 + offset).collect::<Vec<_>>();
    let complete = if audit {
        db.read(&cancel, |s| {
            let mut ordered = Vec::new();
            let mut request = q::PageRequest::new(1000).unwrap();
            loop {
                let part = s.page(&query, &request, c)?;
                for id in part.ids {
                    let id = id.0 + offset;
                    assert!(
                        ordered.last().is_none_or(|old| *old < id),
                        "ordered page repeated or reversed ID"
                    );
                    ordered.push(id);
                }
                assert!(ordered.len() as u64 <= count, "page exceeds count");
                match part.next {
                    Some(cursor) => request = q::PageRequest::new(1000).unwrap().after(cursor),
                    None => break,
                }
            }
            assert_eq!(ordered.len() as u64, count);
            assert_eq!(&ordered[..ids.len()], ids.as_slice());
            Ok(ordered)
        })
        .unwrap()
    } else {
        Vec::new()
    };
    let details = if audit {
        db.read(&cancel, |s| {
            assert_eq!(s.query_count(&query)?, count);
            let next = if let Some(cursor) = page.next.clone() {
                s.page(&query, &q::PageRequest::new(25).unwrap().after(cursor), c)?
                    .ids
                    .iter()
                    .map(|id| id.0 + offset)
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            };
            let mut witnesses = Vec::new();
            if case != "all" {
                for id in page.ids.iter().take(4) {
                    let w = s.record_witnesses(
                        *id,
                        &query
                            .clone()
                            .with_projection(q::Projection::FirstWitnessPerClause),
                        c,
                    )?;
                    witnesses.push(format!("{w:?}"));
                }
            }
            Ok(json!({"next":next,"witnesses":witnesses}))
        })
        .unwrap()
    } else {
        Value::Null
    };
    json!({"elapsed_ns":ns,"signature":[count,ids],"audit":details,"complete_ids":complete})
}
fn main() {
    let a: Vec<_> = std::env::args().collect();
    let mode = &a[1];
    let path = Path::new(&a[2]);
    let c = Cancel::default();
    if mode == "build" {
        let db = plybyte::NativeDatabase::create(
            path,
            plybyte::IndexOptions::COMPACT,
            Default::default(),
        )
        .unwrap();
        let now = Instant::now();
        let r = db
            .import_pgn(BufReader::new(std::fs::File::open(&a[3]).unwrap()), 256, &c)
            .unwrap();
        let import_ns = now.elapsed().as_nanos();
        assert_eq!(r.committed, a[4].parse::<u64>().unwrap());
        let now = Instant::now();
        if a[5] == "reference" {
            db.set_indexes(r.snapshot, plybyte::IndexOptions::REFERENCE, &c)
                .unwrap();
        }
        println!(
            "{}",
            json!({"games":r.committed,"import_ns":import_ns,"index_ns":now.elapsed().as_nanos()})
        );
        return;
    }
    let audit = a.get(4).is_some_and(|x| x == "audit");
    if mode == "scid" || mode == "scid-certified" {
        let db = scidvault::Database::open(path, Default::default(), &c).unwrap();
        if mode == "scid-certified" {
            db.read(&c, |s| {
                s.prepare_reachability_with_workers(64 * 1024 * 1024, 4)
            })
            .unwrap();
        }
        println!("{}", run(&db, 1, &a[3], audit));
    } else {
        assert!(mode == "compact" || mode == "reference");
        let db = plybyte::NativeDatabase::open(
            path,
            plybyte::NativeOptions {
                max_read_age: std::time::Duration::from_secs(900),
                ..Default::default()
            },
        )
        .unwrap();
        println!("{}", run(&db, 0, &a[3], audit));
    }
}
