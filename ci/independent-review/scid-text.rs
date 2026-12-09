    #[test]
    fn independent_canonical_source_roundtrip() {
        use chessdb::metadata::{Fact, MetadataView, TextField};
        let tmp = Temp(std::env::temp_dir().join(format!("scid-source-facts-{}", std::process::id())));
        let mut record = game();
        record.attributes.source = Some("Public review fixture".into());
        record.attributes.annotator = Some("Example annotator".into());
        assert_eq!(record.text(TextField::Source), Fact::Value("Public review fixture"));
        let cancel = Cancel::default();
        crate::codec::logical_writer::create4(&tmp.0, [Ok(&record)], &cancel).unwrap();
        let db = Database::open(&tmp.0.join("database.si4"), source::Limits {
            index_bytes: 1 << 20, name_bytes: 1 << 20,
        }).unwrap();
        db.read(&cancel, |s| {
            let result = s.read_record(GameId(0), &mut Scratch::default())?;
            for (field, tag, expected) in [
                (TextField::Source, "Source", "Public review fixture"),
                (TextField::Annotator, "Annotator", "Example annotator"),
            ] {
                assert_eq!(result.record.game.header.tags.get(tag).map(String::as_str), Some(expected));
                println!("{tag}: authored={:?}, returned={:?}, raw tag={expected}", record.text(field), result.record.text(field));
                assert_eq!(result.record.text(field), Fact::Missing);
            }
            Ok(())
        }).unwrap();
    }
