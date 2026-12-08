// External diagnostic only; unsafe is confined to the standard allocator
// instrumentation. The production ChessDB library remains safe Rust.
use std::{alloc::{GlobalAlloc,Layout,System},hint::black_box,sync::atomic::{AtomicBool,AtomicU64,Ordering::Relaxed},time::Instant};
struct Counter;
static TRACK:AtomicBool=AtomicBool::new(false);
static N:AtomicU64=AtomicU64::new(0);
static BYTES:AtomicU64=AtomicU64::new(0);
unsafe impl GlobalAlloc for Counter{
    unsafe fn alloc(&self,l:Layout)->*mut u8{
        let p=unsafe{System.alloc(l)};
        if !p.is_null()&&TRACK.load(Relaxed){N.fetch_add(1,Relaxed);BYTES.fetch_add(l.size()as u64,Relaxed);}
        p
    }
    unsafe fn dealloc(&self,p:*mut u8,l:Layout){unsafe{System.dealloc(p,l)}}
    unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8{
        let p=unsafe{System.realloc(p,l,n)};
        if !p.is_null()&&TRACK.load(Relaxed){N.fetch_add(1,Relaxed);BYTES.fetch_add(n as u64,Relaxed);}
        p
    }
}
#[global_allocator]static ALLOC:Counter=Counter;
#[allow(dead_code)] mod codec;
#[allow(dead_code)] mod metadata_projection;
#[allow(dead_code)] mod logical_reader;
use chessdb::{GameId,metadata::*,query::Snapshot,record::Cancel};
use metadata_projection::{HeaderView,rating_kind};
use std::hash::{Hash,Hasher,DefaultHasher};
const SNAP:Snapshot=Snapshot{source:[7;16],generation:1};
static SCHEMA:ProvenanceSchema=ProvenanceSchema::new("forceply.scidvault","si4-index",1);
const FIELDS:[TextField;6]=[TextField::White,TextField::Black,TextField::Event,TextField::Site,TextField::Round,TextField::Eco];
fn fact<T>(h:&mut DefaultHasher,f:Fact<T>,value:impl FnOnce(&mut DefaultHasher,T)){
    match f{Fact::Value(v)=>{0u8.hash(h);value(h,v)},Fact::Missing=>1u8.hash(h),Fact::Undecodable=>2u8.hash(h),Fact::Unsupported=>3u8.hash(h)}
}
fn date(h:&mut DefaultHasher,d:PartialDate){d.year.hash(h);d.month.hash(h);d.day.hash(h);}
fn digest(h:&mut DefaultHasher,v:&impl MetadataView){
    for f in FIELDS{fact(h,v.text(f),|h,s|s.hash(h));}
    for side in [PlayerSide::White,PlayerSide::Black]{
        for k in 0..7{fact(h,v.rating(side,rating_kind(k).unwrap()),|h,v|v.hash(h));}
    }
    fact(h,v.date(),date);fact(h,v.event_date(),date);
    for u in [CountUnit::Plies,CountUnit::FullMoves]{
        fact(h,v.reported_count(u),|h,c|{c.value.hash(h);match c.precision{CountPrecision::Exact=>0u8.hash(h),CountPrecision::Unspecified=>1u8.hash(h),CountPrecision::Saturated=>2u8.hash(h),CountPrecision::Modulo(n)=>{3u8.hash(h);n.hash(h)},_=>panic!()}})
    }
    fact(h,v.score(),|h,s|(s as u8).hash(h));
    fact(h,v.eco_code(),|h,c|{c.code.hash(h);c.extension.map(|e|(e.scheme as u8,e.subdivision)).hash(h)});
    fact(h,v.award_method(),|h,a|(a as u8).hash(h));
}
fn provenance(h:&mut DefaultHasher,p:ProvenanceView<'_>){
    p.namespace.hash(h);p.schema.hash(h);p.revision.hash(h);
    p.origin.map(|s|(s.source,s.generation)).hash(h);
    p.source_record.map(|id|id.0).hash(h);p.bytes.hash(h);
}
fn parity(v:&impl MetadataView,w:&impl MetadataView){
    for f in FIELDS{assert_eq!(v.text(f),w.text(f),"{f:?}")}
    for side in [PlayerSide::White,PlayerSide::Black]{
        for k in 0..7{let k=rating_kind(k).unwrap();assert_eq!(v.rating(side,k),w.rating(side,k),"{side:?} {k:?}")}
        let k=RatingKind{system:RatingSystem::Elo,category:RatingCategory::Blitz};
        assert_eq!(v.rating(side,k),Fact::Unsupported);assert_eq!(w.rating(side,k),Fact::Unsupported);
    }
    assert_eq!(v.date(),w.date());assert_eq!(v.event_date(),w.event_date());
    assert_eq!(v.score(),w.score());assert_eq!(v.award_method(),w.award_method());assert_eq!(v.eco_code(),w.eco_code());
    for u in [CountUnit::Plies,CountUnit::FullMoves]{assert_eq!(v.reported_count(u),w.reported_count(u))}
}
fn main()->Result<(),Box<dyn std::error::Error>>{
    let path=std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    let mode=std::env::args().nth(2).unwrap();
    let idx=std::fs::read(&path)?;let index=codec::Index::parse(&idx)?;
    let names=codec::Names::parse(&std::fs::read(path.with_extension("sn4"))?)?;
    let games=std::fs::read(path.with_extension("sg4"))?;
    let cancel=Cancel::default();let mut scratch=logical_reader::Scratch::default();
    let mut ids=vec![];let mut rejected=vec![];
    let mut golden=DefaultHasher::new();
    for i in 0..index.len(){
        let id=GameId(i as u64);let row=index.view(i).unwrap();let view=HeaderView::new(row,&names);
        match logical_reader::project(id,SNAP,row,&names,index.record(i,&games)?,&mut scratch,&cancel){
            Ok((r,_))=>{
                parity(&view,&r);
                let p=ProvenanceView::from_static(&SCHEMA,Some(SNAP),Some(id),row.bytes())?;
                assert_eq!(r.attributes.provenance.as_ref().unwrap().view(),p);
                digest(&mut golden,&view);provenance(&mut golden,p);ids.push(i);
            }
            Err(e)=>rejected.push((i,e.to_string()))
        }
    }
    let expected=golden.finish();
    let mut run=||->u64{
        let mut hash=DefaultHasher::new();
        for &i in black_box(&ids){
            let id=GameId(i as u64);let row=index.view(i).unwrap();
            match mode.as_str(){
                "borrowed"=>{let view=HeaderView::new(row,&names);digest(&mut hash,&view);provenance(&mut hash,ProvenanceView::from_static(&SCHEMA,Some(SNAP),Some(id),row.bytes()).unwrap());}
                "owned"=>{let (r,_)=logical_reader::project(id,SNAP,row,&names,index.record(i,&games).unwrap(),&mut scratch,&cancel).unwrap();digest(&mut hash,&r);provenance(&mut hash,r.attributes.provenance.as_ref().unwrap().view());black_box(&r);}
                _=>panic!("mode"),
            }
        }
        hash.finish()
    };
    assert_eq!(run(),expected);
    N.store(0,Relaxed);BYTES.store(0,Relaxed);TRACK.store(true,Relaxed);
    let h=run();TRACK.store(false,Relaxed);assert_eq!(h,expected);
    let allocs=N.load(Relaxed);let bytes=BYTES.load(Relaxed);
    let mut times=vec![];
    for n in 0..7{let t=Instant::now();assert_eq!(black_box(run()),expected);if n>0{times.push(t.elapsed().as_nanos())}}
    times.sort_unstable();
    println!("{{\"records\":{},\"rejected\":{},\"digest\":{},\"ns\":{},\"allocs\":{},\"bytes\":{}}}",ids.len(),rejected.len(),expected,(times[2]+times[3])/2,allocs,bytes);
    if !rejected.is_empty(){eprintln!("strict rejection list {rejected:?}")}
    Ok(())
}
