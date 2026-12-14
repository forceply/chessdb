#!/usr/bin/env python3
# Adapt ForcePly's existing black-box API benchmark only.
# Never inspect official SCID implementation or clean-room Room 1.
from pathlib import Path
import sys
p=Path(sys.argv[1])
s=p.read_text()
a=s.index('  check(mode=="query","mode");')
b=s.index(' }catch(',a)
s=s[:a]+'''  check(mode=="all" || mode=="root" || mode=="e4" || mode=="sicilian","case");
  check(db.open(family,FMODE_ReadOnly,argv[3])==OK,"open");
  auto open=ns(t);
  auto begin=Clock::now();
  Filter storage(db.numGames()); HFilter f(&storage);
  if(mode!="all"){
    Position p;
    const char* fen=mode=="root"?"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1":
      mode=="e4"?"rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1":
      "rnbqkbnr/pp2pppp/3p4/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 0 3";
    check(p.ReadFromFEN(fen)==OK,"fen");
    SearchPos search(p);check(search.setFilter(db,f,Progress{}),"position search");
  }
  size_t count=f.size();std::vector<gamenumT> ids;
  for(auto i:f){if(ids.size()==25)break;ids.push_back(i+1);}
  auto elapsed=ns(begin);
  std::cout<<"{\\"elapsed_ns\\":"<<elapsed<<",\\"open_ns\\":"<<open<<",\\"signature\\":["<<count<<",[";
  for(size_t i=0;i<ids.size();i++){if(i)std::cout<<",";std::cout<<ids[i];}
  std::cout<<"]]}\\n";
'''+s[b:]
p.write_text(s)
