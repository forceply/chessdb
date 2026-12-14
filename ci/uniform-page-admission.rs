    #[test]
    fn research_uniform_page_preserves_scope_gaps_and_cursor() {
        use chessdb::query as q;
        let root=plybyte_index::create_scratch_dir(&std::env::temp_dir(),"research-uniform").unwrap();
        struct Cleanup(std::path::PathBuf);
        impl Drop for Cleanup { fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);} }
        let _cleanup=Cleanup(root.clone());
        let db=UnifiedLab::open(&root.join("db"),&root,Some([89;16])).unwrap();
        let c=Cancel::default();
        let g=plybyte_conformance::sample_game();
        let all=q::Query::new(q::Expr::True);
        let rootq=q::Query::new(q::Expr::atom(q::RecordAtom::Exists(q::PositionSearch::new(
            q::Expr::atom(q::BoardAtom::Exact(q::ExactPosition::from_board(&gigachess::Board::startpos()))),
            q::Window::new(1,u16::MAX,1,chessdb::MoveNumbering::Relative,q::VariationScope::Mainline).unwrap()
        ).unwrap())));
        let req=q::PageRequest::new(1).unwrap().with_total();
        let sid=db.read(|p,_|Ok(p.id())).unwrap();
        let (sid,ids)=db.apply(sid,vec![Mutation::Insert(g.clone()),Mutation::Insert(g.clone()),Mutation::Insert(g.clone())],&c).unwrap();
        let (sid,_)=db.apply(sid,vec![Mutation::Delete(ids[1])],&c).unwrap();
        let (oldcursor,next)=db.read(|p,c|{
            assert!(p.research_uniform_page(&all,&req,c)?.is_none());
            assert_eq!(p.verify(c)?,2);
            for query in [&all,&rootq] {
                let a=p.shared_query_page_replay_control(query,&req,c)?.page;
                let b=p.research_uniform_page(query,&req,c)?.unwrap().page;
                assert_eq!(a,b);
                assert_eq!(b.ids,vec![ids[0]]);
                assert_eq!(b.exact_total,Some(2));
                let next=q::PageRequest::new(1).unwrap().with_total().after(b.next.unwrap());
                assert_eq!(p.research_uniform_page(query,&next,c)?.unwrap().page,p.shared_query_page_replay_control(query,&next,c)?.page);
                let last=p.research_uniform_page(query,&next,c)?.unwrap().page;
                assert_eq!(last.ids,vec![ids[2]]);
                assert!(last.next.is_none());
                assert_eq!(last.exact_total,Some(2));
                assert_eq!(p.research_uniform_page(query,&q::PageRequest::count_only(),c)?.unwrap().page.exact_total,Some(2));
            }
            let cursor=p.shared_query_page(&all,&req,c)?.next.unwrap();
            assert!(p.research_uniform_page(&rootq,&q::PageRequest::new(1).unwrap().after(cursor.clone()),c).is_err());
            assert!(p.research_uniform_page(&all.clone().with_sort(q::Sort::WhiteEloDescending),&req,c)?.is_none());
            let stop=Cancel::default();stop.cancel();
            assert!(p.research_uniform_page(&all,&req,&stop).is_err());
            assert!(p.verify(&stop).is_err());
            assert!(p.research_uniform_page(&all,&req,c)?.is_none());
            assert_eq!(p.verify(c)?,2);
            let mut custom=g.clone();
            custom.start=Start::Fen{fen:"4k3/8/8/8/8/8/8/4K3 w - - 0 1".into(),chess960:false};
            custom.line.moves.clear();custom.header.mainline_plies=0;
            let (next,_)=std::thread::scope(|scope|scope.spawn(||db.apply(sid,vec![Mutation::Insert(custom)],c)).join().unwrap())?;
            assert_eq!(p.research_uniform_page(&rootq,&req,c)?.unwrap().page.exact_total,Some(2));
            Ok((cursor,next))
        }).unwrap();
        let sid=next;
        db.read(|p,c|{
            assert!(p.research_uniform_page(&all,&req,c)?.is_none());
            assert_eq!(p.verify(c)?,3);
            assert!(p.research_uniform_page(&rootq,&req,c)?.is_none());
            assert_eq!(p.research_uniform_page(&all,&req,c)?.unwrap().page.exact_total,Some(3));
            assert!(p.research_uniform_page(&all,&q::PageRequest::new(1).unwrap().after(oldcursor),c).is_err());
            Ok(())
        }).unwrap();
        let mut analysis=g.clone();
        analysis.header.result=Fact::Value(Score::Unfinished);
        let mut attrs=RecordAttributes::authored(&analysis).unwrap();
        attrs.kind=RecordKind::Analysis;
        let (_,extra)=db.apply(sid,vec![Mutation::InsertRecord(PlayableRecord{game:analysis,attributes:attrs})],&c).unwrap();
        db.read(|p,c|{
            assert_eq!(p.verify(c)?,4);
            assert!(p.research_uniform_page(&all,&req,c)?.is_none());
            assert!(p.research_uniform_page(&rootq,&req,c)?.is_none());
            assert_eq!(p.shared_query_page(&all,&req,c)?.exact_total,Some(3));
            assert_eq!(p.shared_query_page(&all.clone().with_eligibility(q::Eligibility::Analysis),&req,c)?.ids,extra);
            Ok(())
        }).unwrap();
        let mut tx=db.env.write_txn().unwrap();
        db.tables.moves.put(&mut tx,&key(ids[0]),&[0u8,0u8]).unwrap();tx.commit().unwrap();
        db.read(|p,c|{
            assert!(p.verify(c).is_err());
            assert!(p.research_uniform_page(&all,&req,c)?.is_none());
            Ok(())
        }).unwrap();
        db.close();
    }
