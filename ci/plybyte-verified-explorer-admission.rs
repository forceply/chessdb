    #[test]
    fn research_verified_explorer_is_bound_to_exact_read_transaction() {
        use chessdb::query as q;
        use chessdb_exec::query::ExplorerOutput;
        let root = plybyte_index::create_scratch_dir(&std::env::temp_dir(), "research-proof-pin").unwrap();
        struct Cleanup(std::path::PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
        }
        let _cleanup=Cleanup(root.clone());
        let db=UnifiedLab::open(&root.join("db"), &root, Some([88;16])).unwrap();
        let cancel=Cancel::default();
        let mut g=plybyte_conformance::sample_game();
        let sid=db.read(|p,_|Ok(p.id())).unwrap();
        let (sid,ids)=db.apply(sid,vec![Mutation::Insert(g.clone())],&cancel).unwrap();
        g.header.id=ids[0];
        let mut b=gigachess::Board::startpos();
        b.play_checkered(gigachess::Move::from_word(g.line.moves[0].word)).unwrap();
        let target=q::ExactPosition::from_board(&b);
        let query=q::Query::new(q::Expr::True);
        let req=q::PageRequest::new(10).unwrap().with_total();
        let scan=|p:&Pinned<'_>, c:&Cancel| -> Result<_> {
            p.shared_opening_output_profile(&query,&target,&req,c,false,ExplorerOutput::Rows,false,false).map(|x|x.0)
        };
        let next=db.read(|p,c| {
            assert_eq!(p.id(),sid);
            assert!(p.research_probe(&target).is_none());
            let expected=scan(p,c)?;
            assert_eq!(expected.page.ids,ids);
            assert_eq!(p.verify(c)?,1);
            assert!(p.research_probe(&target).is_some());
            assert_eq!(scan(p,c)?,expected);
            let stopped=Cancel::default(); stopped.cancel();
            assert!(p.verify(&stopped).is_err());
            assert!(p.research_probe(&target).is_none());
            assert!(scan(p,&stopped).is_err());
            assert_eq!(p.verify(c)?,1);
            let mut changed=g.clone();
            changed.line.moves.clear();
            changed.header.mainline_plies=0;
            let (next,_)=std::thread::scope(|scope| {
                scope.spawn(|| db.apply(sid,vec![Mutation::Replace(changed)],&cancel)).join().unwrap()
            })?;
            assert_ne!(sid,next);
            assert_eq!(p.id(),sid);
            assert!(p.research_probe(&target).is_some());
            assert_eq!(scan(p,c)?,expected);
            Ok(next)
        }).unwrap();
        db.read(|p,c| {
            assert_eq!(p.id(),next);
            assert!(p.research_probe(&target).is_none());
            let empty=scan(p,c)?;
            assert!(empty.page.ids.is_empty());
            assert_eq!(p.verify(c)?,1);
            assert_eq!(scan(p,c)?,empty);
            Ok(())
        }).unwrap();

        // Fixture-local raw payload corruption, bypassing the ordinary
        // mutation API only to verify that failed admission remains closed.
        let mut txn=db.env.write_txn().unwrap();
        db.tables.moves.put(&mut txn,&key(ids[0]),&[0u8,0u8]).unwrap();
        txn.commit().unwrap();
        db.read(|p,c| {
            assert!(p.research_probe(&target).is_none());
            assert!(p.verify(c).is_err());
            assert!(p.research_probe(&target).is_none());
            assert!(scan(p,c).is_err());
            Ok(())
        }).unwrap();
        db.close();
    }
