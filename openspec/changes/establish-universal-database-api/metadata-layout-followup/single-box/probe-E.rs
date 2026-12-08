// External diagnostic only; unsafe is confined to the standard allocator
// instrumentation. The production ChessDB library remains safe Rust.
use chessdb::{GameId, metadata::*, record::{Entity, Game,Header,Line,Start, records::{PlayableRecord,RecordAttributes}}};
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
const NON_ELO:RatingKind=RatingKind{system:RatingSystem::Uscf,category:RatingCategory::Unspecified};
static SCHEMA:ProvenanceSchema=ProvenanceSchema::new("io.forceply.layout","fixture",1);
fn make(i:usize,kind:&str)->PlayableRecord{
    let id=GameId(i as u64);
    let game=Game{
        header:Header{id,white:Entity::default(),black:Entity::default(),event:Entity::default(),site:Entity::default(),
            date:PartialDate{year:2024,month:Some(1),day:Some(1)},
            white_elo:Fact::Value((1500+i%1200) as u32),black_elo:Fact::Value(1900),result:Fact::Value(Score::WhiteWin),
            eco:None,round:None,tags:Default::default(),mainline_plies:0},
        start:Start::Standard,line:Line::default()};
    let mut attributes=RecordAttributes::authored(&game).unwrap();
    if kind!="bare"{
        let scalars=MetadataScalars{
            event_date:match i%4{0=>Fact::Missing,1=>Fact::Unsupported,2=>Fact::Undecodable,_=>Fact::Value(PartialDate{year:2020,month:None,day:None})},
            award_method:if i%19==0{Fact::Value(AwardMethod::Forfeit)}else{Fact::Unsupported},
            counts:[Fact::Unsupported,Fact::Value(ReportedCount{unit:CountUnit::FullMoves,value:(i%90)as u32,precision:CountPrecision::Unspecified})],
            ..Default::default()
        };
        let mut details=MetadataDetails::default();
        if kind=="rare"&&i%4==0{
            details.ratings[0].set(NON_ELO,Fact::Value(2100)).unwrap();
            details.provenance.push(SourceProvenance::from_static(&SCHEMA,Some(id),b"native facts").unwrap());
            details.undecodable_text.push(TextField::White);
        }
        attributes.additional=AdditionalMetadata::new(scalars,details);
    }
    PlayableRecord{game,attributes}
}
fn fact_num<T>(v:Fact<T>,f:impl FnOnce(T)->u64)->u64{
    match v{Fact::Value(x)=>f(x)+10,Fact::Missing=>1,Fact::Undecodable=>2,Fact::Unsupported=>3}
}
fn digest(r:&PlayableRecord)->u64{
    fact_num(r.event_date(),|x|x.year as u64)+
    fact_num(r.reported_count(CountUnit::FullMoves),|x|x.value as u64)+
    fact_num(r.rating(PlayerSide::White,NON_ELO),u64::from)+
    fact_num(r.rating(PlayerSide::White,RatingKind::ELO),u64::from)+
    fact_num(r.award_method(),|_|1)+
    fact_num(r.text(TextField::White),|s|s.len()as u64)
}
fn expected(i:usize,kind:&str)->u64{
    let mut d=1500+(i%1200)as u64+10;
    d+=if kind=="bare"{3+3+3+3+1}else{
        (match i%4{0=>1,1=>3,2=>2,_=>2030})+
        ((i%90)as u64+10)+
        (if kind=="rare"&&i%4==0{2110}else{3})+
        (if i%19==0{11}else{3})+
        (if kind=="rare"&&i%4==0{2}else{1})
    };
    d
}
fn main(){
    let args:Vec<_>=std::env::args().collect();let kind=args[1].as_str();let mode=args[2].as_str();
    let count:usize=args[3].parse().unwrap();
    let expected:u64=(0..count).map(|i|expected(i,kind)).sum();
    let input=if mode=="scan"||mode=="clone"{(0..count).map(|i|make(i,kind)).collect::<Vec<_>>()}else{Vec::new()};
    let execute=||->u64{
        match mode{
            "stream"=>(0..count).map(|i|{let r=black_box(make(i,kind));digest(&r)}).sum(),
            "bulk"=>{let rs:Vec<_>=(0..count).map(|i|make(i,kind)).collect();black_box(&rs).iter().map(digest).sum()},
            "scan"=>black_box(&input).iter().map(digest).sum(),
            "clone"=>{let rs=black_box(&input).clone();black_box(&rs).iter().map(digest).sum()},
            _=>panic!()
        }
    };
    N.store(0,Relaxed);BYTES.store(0,Relaxed);TRACK.store(true,Relaxed);
    let d=execute();TRACK.store(false,Relaxed);assert_eq!(d,expected);
    let allocs=N.load(Relaxed);let bytes=BYTES.load(Relaxed);
    let mut times=vec![];
    for i in 0..4{let t=Instant::now();let d=execute();let ns=t.elapsed().as_nanos();assert_eq!(black_box(d),expected);if i!=0{times.push(ns)}}
    times.sort_unstable();
    println!("{{\"ns\":{},\"allocs\":{allocs},\"bytes\":{bytes},\"digest\":{expected},\"record_size\":{},\"attributes_size\":{},\"additional_size\":{}}}",times[1],std::mem::size_of::<PlayableRecord>(),std::mem::size_of::<RecordAttributes>(),std::mem::size_of::<AdditionalMetadata>());
}
