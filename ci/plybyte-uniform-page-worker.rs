use chessdb::{
    MoveNumbering, query as q,
    query::QueryPages,
    read::{Database, SearchCount},
    record::Cancel,
};
use gigachess::{Board, Move, Square};
use serde_json::json;
use std::{path::Path, time::Instant};
fn query(case: &str) -> q::Query {
    if case == "all" {
        return q::Query::new(q::Expr::True);
    }
    let mut board = Board::startpos();
    if case == "e4" {
        board
            .play(Move::new(
                Square::from_alg("e2").unwrap(),
                Square::from_alg("e4").unwrap(),
                None,
            ))
            .unwrap();
    }
    let window = q::Window::new(
        1,
        u16::MAX,
        1,
        MoveNumbering::Relative,
        q::VariationScope::Mainline,
    )
    .unwrap();
    q::Query::new(q::Expr::atom(q::RecordAtom::Exists(
        q::PositionSearch::new(
            q::Expr::atom(q::BoardAtom::Exact(q::ExactPosition::from_board(&board))),
            window,
        )
        .unwrap(),
    )))
}
fn main() {
    let a: Vec<_> = std::env::args().collect();
    let c = Cancel::default();
    let path = Path::new(&a[2]);
    if a[1] == "build" {
        let db = plybyte::NativeDatabase::create(
            path,
            plybyte::IndexOptions::COMPACT,
            Default::default(),
        )
        .unwrap();
        let t = Instant::now();
        let r = plybyte::native_import::import_chessbase(
            &db,
            Path::new(&a[3]),
            plybyte::records::Eligibility::Games,
            256,
            &c,
        )
        .unwrap();
        assert_eq!(r.committed, a[4].parse::<u64>().unwrap());
        println!(
            "{}",
            json!({"games":r.committed,"import_ns":t.elapsed().as_nanos()})
        );
        return;
    }
    let verify = a[1] == "verified";
    assert!(verify || a[1] == "unverified");
    let db = plybyte::NativeDatabase::open(path, Default::default()).unwrap();
    let t = Instant::now();
    let data=db.read(&c,|s|{
        let t=Instant::now();
        let verified=if verify{Some(s.verify()?)}else{None};
        let verify_ns=t.elapsed().as_nanos();
        let mut out=Vec::new();
        for case in ["all","root","e4"]{
            let query=query(case);
            let c=q::Cancellation::default();
            let request=q::PageRequest::new(25).unwrap().with_total();
            let t=Instant::now();
            let page=s.page(&query,&request,c)?;
            let counted_ns=t.elapsed().as_nanos();
            let t=Instant::now();
            let count=s.query_count(&query)?;
            let count_ns=t.elapsed().as_nanos();
            assert_eq!(page.exact_total,Some(count));
            let t=Instant::now();
            let first=s.page(&query,&q::PageRequest::new(25).unwrap(),c)?;
            let first_ns=t.elapsed().as_nanos();
            assert_eq!(first.ids,page.ids);
            let t=Instant::now();
            let next=match page.next.clone(){Some(cursor)=>Some(s.page(&query,&q::PageRequest::new(25).unwrap().after(cursor).with_total(),c)?),None=>None};
            let next_ns=t.elapsed().as_nanos();
            if let Some(next)=&next{assert_eq!(next.exact_total,Some(count));assert!(page.ids.last()<next.ids.first());}
            out.push(json!({"case":case,"counted_ns":counted_ns,"count_ns":count_ns,"first_ns":first_ns,"next_ns":next_ns,
              "signature":[count,page.ids.iter().map(|id|id.0).collect::<Vec<_>>(),next.as_ref().map(|p|p.ids.iter().map(|id|id.0).collect::<Vec<_>>()),next.as_ref().is_some_and(|p|p.next.is_some())]}));
        }
        Ok(json!({"verified":verified,"verify_ns":verify_ns,"rows":out}))
    }).unwrap();
    println!(
        "{}",
        json!({"pin_wall_ns":t.elapsed().as_nanos(),"data":data})
    );
}
