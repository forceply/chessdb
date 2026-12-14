//! Exact same physical native database, all arms and verifier in one pinned read.
use chessdb::{
    query as q,
    read::{
        Database, OpeningCount, OpeningRows, OpeningStatistics, PreparedOpening,
        PreparedOpeningExplorer,
    },
    record::Cancel,
};
use gigachess::{Board, Move, Square};
use serde_json::json;
use std::{path::Path, time::Instant};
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
    let audit = a.get(3).is_some_and(|v| v == "audit");
    let db = plybyte::NativeDatabase::open(path, Default::default()).unwrap();
    let total = Instant::now();
    let data=db.read(&c,|s|{
        let t=Instant::now();
        let verified=if verify {Some(s.verify()?)} else {None};
        let verify_ns=t.elapsed().as_nanos();
        let mut out=Vec::new();
        for case in ["root","e4","sicilian","rated"] {
            let target=match case{
                "root"=>exact(&[]),
                "e4"=>exact(&[("e2","e4")]),
                _=>exact(&[("e2","e4"),("c7","c5"),("g1","f3"),("d7","d6")])
            };
            let selection=q::Query::new(if case=="rated" {
                q::Expr::atom(q::RecordAtom::Metadata(q::MetadataAtom::Rating{
                    side:q::PlayerSide::White,kind:q::RatingKind::ELO,min:Some(2400),max:None,
                }))
            } else {q::Expr::True});
            let sorted=selection.clone().with_sort(q::Sort::WhiteEloDescending);
            let req=q::PageRequest::new(25).unwrap().with_total();
            let t=Instant::now();
            let p=s.prepare_opening(&selection,&target,Default::default())?;
            let prepare_ns=t.elapsed().as_nanos();
            let t=Instant::now();
            let count=s.prepared_opening_count(&p)?;
            let stats=s.prepared_opening_statistics(&p)?;
            let rows=s.prepared_opening_rows(&p,&sorted,&target,&req)?;
            let next=match rows.page.next.clone(){
                Some(cursor)=>Some(s.prepared_opening_rows(&p,&sorted,&target,&q::PageRequest::new(25).unwrap().after(cursor))?),
                None=>None
            };
            let reuse_ns=t.elapsed().as_nanos();
            let t=Instant::now();
            let normal=(s.opening_count(&selection,&target)?,s.opening_statistics(&selection,&target)?,s.opening_rows(&sorted,&target,&req)?);
            let ordinary_ns=t.elapsed().as_nanos();
            assert_eq!(normal,(count,stats.clone(),rows.clone()));
            assert_eq!(stats.total,count);
            let mut hash=0xcbf29ce484222325u64;
            let mut scanned=0u64;
            if audit{
                let mut request=q::PageRequest::new(1000).unwrap();
                loop{
                    let page=s.prepared_opening_rows(&p,&selection,&target,&request)?;
                    for r in &page.rows{
                        scanned+=1;
                        for n in [r.id.0,u64::from(r.ply),r.next.map_or(65536,u64::from)]{
                            hash=(hash^n).wrapping_mul(0x100000001b3);
                        }
                    }
                    if let Some(cursor)=page.page.next{request=q::PageRequest::new(1000).unwrap().after(cursor)}
                    else{break}
                }
                assert_eq!(scanned,count);
            }
            out.push(json!({"case":case,"prepare_ns":prepare_ns,"reuse_ns":reuse_ns,"ordinary_ns":ordinary_ns,"retained_bytes":p.retained_bytes(),"signature":[count,format!("{:?}",stats.continuations),format!("{:?}",rows.rows),format!("{:?}",next.as_ref().map(|p|&p.rows))],"audit":if audit {Some([scanned,hash])}else{None}}));
        }
        Ok(json!({"verify_ns":verify_ns,"verified":verified,"rows":out}))
    }).unwrap();
    println!(
        "{}",
        json!({"pin_wall_ns":total.elapsed().as_nanos(),"data":data})
    );
}
