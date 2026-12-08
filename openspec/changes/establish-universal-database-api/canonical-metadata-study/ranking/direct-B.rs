use chessdb_exec::query::{PageCollector,ExplorerCollector,ExplorerOutput,MatchCount,CompiledMetadata,RankedPage};
use chessdb::{GameId,query::*};
use std::{hint::black_box,time::Instant};
struct Caps;
impl Capabilities for Caps {
 fn field(&self,_:Field)->bool{true}
 fn eligibility(&self,_:Eligibility)->bool{true}
 fn sort(&self,_:Sort)->bool{true}
 fn projection(&self,p:Projection)->bool{p==Projection::Ids}
 fn record_atom(&self,_:&RecordAtom)->bool{true}
}
struct Facts(u32,u32);
impl MetadataView for Facts{
 fn text(&self,_:TextField)->Fact<&str>{Fact::Missing}
 fn number(&self,_:NumberField)->Fact<u32>{Fact::Unsupported}
 fn rating(&self,side:PlayerSide,kind:RatingKind)->Fact<u32>{
  if kind!=RatingKind::ELO{return Fact::Unsupported;}
  let x=match side{PlayerSide::White=>self.0,PlayerSide::Black=>self.1};
  if x==0{Fact::Missing}else{Fact::Value(x)}
 }
}
#[inline(always)] fn selected(f:&Facts)->bool{(f.0 ^ f.1)&7 != 0}
fn main(){
 let a:Vec<_>=std::env::args().collect();
 let kind=&a[1]; let n:usize=a[2].parse().unwrap();let limit:usize=a[3].parse().unwrap();
 let snap=Snapshot{source:[8;16],generation:12};
 let q=Query::new(Expr::True).with_sort(Sort::StrongestDescending);
 let target=ExactPosition::from_board(&gigachess::Board::startpos());
 let mut seed=1729u64;
 let mut data=Vec::with_capacity(n);
 for i in 0..n {
  seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
  let w=if i%11==0{0}else{1000+((seed>>32)%1800)as u32};
  let b=if i%17==0{0}else{1000+((seed>>16)%1800)as u32};
  data.push((GameId(i as u64),Facts(w,b)));
 }
 if kind=="filter"{
  let q=Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Rating{side:PlayerSide::White,kind:RatingKind::ELO,min:Some(2400),max:None})));
  let p=chessdb_exec::query::CompiledMetadata::new(&q,&Caps).unwrap();
  let expected=data.iter().filter(|(_,f)| f.0>=2400).count();
  let mut scratch=String::new();
  let mut ts=Vec::new();
  for i in 0..10 {
   let t=Instant::now();
   let mut count=0;
   for (_,f) in black_box(&data){count+=usize::from(p.evaluate(f,&mut scratch).unwrap()==Truth::Yes);}
   let ns=t.elapsed().as_nanos();
   assert_eq!(black_box(count),expected);
   if i>=2{ts.push(ns)}
  }
  ts.sort_unstable();println!("{}",(ts[3]+ts[4])/2);return
 }
 let mut expected:Vec<_>=data.iter().filter(|(_,f)|selected(f)).map(|(id,Facts(w,b))|{
  let strength=if *w==0||*b==0{2*(*w).max(*b)}else{*w+*b};
  (std::cmp::Reverse(strength),std::cmp::Reverse((*w).max(*b)),*id)
 }).collect();
 expected.sort_unstable();
 let first=if limit==0{PageRequest::count_only()}else{PageRequest::new(limit).unwrap().with_total()};
 let mut request=first.clone();let mut offset=0;
 if kind.ends_with("-next"){
  if kind.starts_with("page"){
   let mut p=PageCollector::new(snap,&q,&first).unwrap();
   for (id,f) in &data{if !selected(f){continue;} p.push(*id,f).unwrap()}
   request=request.after(p.finish().unwrap().next.unwrap());
  }else{
   let mut p=ExplorerCollector::new_mode(snap,&q,&target,&first,&Caps,ExplorerOutput::Rows).unwrap();
   for (id,f) in &data{if !selected(f){continue;} p.push(*id,513,Some(12),f).unwrap()}
   request=request.after(p.finish().unwrap().page.next.unwrap());
  }
  offset=limit;
 }
 let expected:Vec<_>=expected.into_iter().skip(offset).take(limit).map(|x|x.2).collect();
 let mut timings=Vec::new();
 for i in 0..10 {
  let t=Instant::now();
  let (page,rows)=if limit==0{
   let mut count=MatchCount::default();
   request.validated_boundary(snap,&q,if kind.starts_with("page"){None}else{Some(&target)}).unwrap();
   if !kind.starts_with("page"){black_box(CompiledMetadata::new(&q,&Caps).unwrap());}
   for (_,f) in black_box(&data){if selected(f){count.observe().unwrap();}}
   (Page{ids:Vec::new(),next:None,exact_total:Some(count.total())},None)
  }else if kind.starts_with("page"){
   let mut p=RankedPage::new(snap,&q,&request,None).unwrap();
   for (id,f) in black_box(&data){if selected(f){p.push_ranked(SortKey::by_strength(*id,Some(f.0),Some(f.1)),()).unwrap();}}
   (p.finish().unwrap().0,None)
  }else{
   black_box(CompiledMetadata::new(&q,&Caps).unwrap());
   let mut p=RankedPage::new(snap,&q,&request,Some(&target)).unwrap();
   for (id,f) in black_box(&data){if selected(f){p.push_ranked(SortKey::by_strength(*id,Some(f.0),Some(f.1)),ExplorerRow{id:*id,ply:513,next:Some(12)}).unwrap();}}
   let (page,rows)=p.finish().unwrap();(page,Some(rows))
  };
  let ns=t.elapsed().as_nanos();
  assert_eq!(page.ids,expected);assert_eq!(page.exact_total,Some(data.iter().filter(|(_,f)|selected(f)).count() as u64));
  if let Some(rows)=rows{assert_eq!(rows.len(),expected.len());for (r,id) in rows.iter().zip(&expected){assert_eq!((r.id,r.ply,r.next),(*id,513,Some(12)))}}
  if i>=2{timings.push(ns)}
 }
 timings.sort_unstable();
 println!("{}",(timings[3]+timings[4])/2);
}
