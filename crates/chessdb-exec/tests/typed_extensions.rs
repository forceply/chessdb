use chessdb::{
    extension::{Descriptor, Effect, Extension, ExtensionOperation, SchemaId, Version, invoke},
    read::{ClassifiedError, ErrorKind},
    record::Error,
};
use std::cell::Cell;

const REQUEST: SchemaId = SchemaId::new("org.example", "record-id", 1);
const RESPONSE: SchemaId = SchemaId::new("org.example", "native-offset", 1);
const V1: Version = Version {
    major: 1,
    minor: 2,
    patch: 0,
};
const fn descriptor(version: Version, response: SchemaId, effect: Effect) -> Descriptor {
    Descriptor::new(
        "org.example",
        "native-offset",
        version,
        REQUEST,
        response,
        effect,
    )
}
struct NativeOffset;
impl Extension for NativeOffset {
    type Request = chessdb::GameId;
    type Response = u64;
    const DESCRIPTOR: Descriptor = descriptor(V1, RESPONSE, Effect::ReadOnly);
}
struct Driver {
    supported: Option<Descriptor>,
    calls: Cell<u32>,
}
impl ExtensionOperation<NativeOffset> for Driver {
    type Error = Error;
    fn advertised(&self) -> Option<Descriptor> {
        self.supported
    }
    fn execute(&self, id: chessdb::GameId) -> Result<u64, Error> {
        self.supported
            .ok_or(Error::Unsupported("extension operation"))?
            .negotiate(NativeOffset::DESCRIPTOR)?;
        self.calls.set(self.calls.get() + 1);
        Ok(id.0)
    }
}
#[test]
fn typed_dispatch_and_minor_compatibility() {
    let driver = Driver {
        supported: Some(descriptor(
            Version {
                major: 1,
                minor: 3,
                patch: 0,
            },
            RESPONSE,
            Effect::ReadOnly,
        )),
        calls: Cell::new(0),
    };
    assert_eq!(
        invoke::<NativeOffset, _>(&driver, chessdb::GameId(u64::MAX)).unwrap(),
        u64::MAX
    );
    assert_eq!(driver.calls.get(), 1);
}
#[test]
fn unknown_or_incompatible_operations_do_not_execute() {
    for supported in [
        None,
        Some(descriptor(
            Version {
                major: 2,
                minor: 2,
                patch: 0,
            },
            RESPONSE,
            Effect::ReadOnly,
        )),
        Some(descriptor(
            Version {
                major: 1,
                minor: 1,
                patch: 99,
            },
            RESPONSE,
            Effect::ReadOnly,
        )),
        Some(descriptor(
            V1,
            SchemaId::new("org.example", "native-offset", 2),
            Effect::ReadOnly,
        )),
        Some(descriptor(V1, RESPONSE, Effect::Mutating)),
        Some(Descriptor::new(
            "org.other",
            "native-offset",
            V1,
            REQUEST,
            RESPONSE,
            Effect::ReadOnly,
        )),
    ] {
        let driver = Driver {
            supported,
            calls: Cell::new(0),
        };
        assert_eq!(
            invoke::<NativeOffset, _>(&driver, chessdb::GameId(1))
                .unwrap_err()
                .kind(),
            ErrorKind::Unsupported
        );
        assert_eq!(driver.calls.get(), 0);
    }
}
#[test]
fn malformed_identity_and_unstable_versions() {
    for ns in [
        "example",
        "org..example",
        "org.Example",
        "org.example-",
        "org.example/other",
    ] {
        let d = Descriptor::new(ns, "native-offset", V1, REQUEST, RESPONSE, Effect::ReadOnly);
        assert_eq!(d.validate().unwrap_err().kind(), ErrorKind::Invalid);
    }
    let v = Version {
        major: 0,
        minor: 1,
        patch: 0,
    };
    assert!(v.supports(v));
    assert!(!Version { patch: 1, ..v }.supports(v));
}

struct NativeThreshold;
impl chessdb::extension::QueryPredicate for NativeThreshold {
    type Parameters = u64;
    const DESCRIPTOR: Descriptor = Descriptor::new(
        "org.example",
        "native-threshold",
        V1,
        SchemaId::new("org.example", "threshold", 1),
        SchemaId::new("org.example", "truth", 1),
        Effect::ReadOnly,
    );
    fn encode(value: &u64) -> Result<Vec<u8>, Error> {
        Ok(value.to_le_bytes().to_vec())
    }
}
struct ExtensionCaps(bool);
impl chessdb::query::Capabilities for ExtensionCaps {
    fn field(&self, _: chessdb::query::Field) -> bool {
        false
    }
    fn eligibility(&self, _: chessdb::query::Eligibility) -> bool {
        true
    }
    fn sort(&self, _: chessdb::query::Sort) -> bool {
        true
    }
    fn projection(&self, _: chessdb::query::Projection) -> bool {
        true
    }
    fn record_atom(&self, _: &chessdb::query::RecordAtom) -> bool {
        true
    }
    fn extension_predicate(&self, p: &chessdb::extension::Predicate) -> bool {
        use chessdb::extension::QueryPredicate;
        self.0 && p.descriptor() == NativeThreshold::DESCRIPTOR && p.parameters().len() == 8
    }
}
struct NoMetadata;
impl chessdb::query::MetadataView for NoMetadata {
    fn text(&self, _: chessdb::query::TextField) -> chessdb::query::Fact<&str> {
        chessdb::query::Fact::Unsupported
    }
    fn number(&self, _: chessdb::query::NumberField) -> chessdb::query::Fact<u32> {
        chessdb::query::Fact::Unsupported
    }
}
#[test]
fn query_extension_is_fail_closed_and_exactly_cursor_bound() {
    use chessdb::{GameId, extension::Predicate, query as q};
    let query = |threshold| {
        q::Query::new(q::Expr::True.or(q::Expr::atom(q::RecordAtom::Extension(
            Predicate::new::<NativeThreshold>(&threshold).unwrap(),
        ))))
    };
    let first = query(10);
    let changed = query(11);
    assert!(matches!(
        q::validate_capabilities(&first, &ExtensionCaps(false)),
        Err(q::QueryError::Unsupported(_))
    ));
    q::validate_capabilities(&first, &ExtensionCaps(true)).unwrap();
    assert!(matches!(
        chessdb_exec::query::ReplayPlan::new(&first, &ExtensionCaps(true)),
        Err(q::QueryError::Unsupported(_))
    ));
    let snapshot = q::Snapshot {
        source: [33; 16],
        generation: 9,
    };
    let request = q::PageRequest::new(1).unwrap();
    let mut collector =
        chessdb_exec::query::PageCollector::new(snapshot, &first, &request).unwrap();
    collector.push(GameId(0), &NoMetadata).unwrap();
    collector.push(GameId(19), &NoMetadata).unwrap();
    let cursor = collector.finish().unwrap().next.unwrap();
    let bytes = cursor.encode().unwrap();
    assert_eq!(
        q::Cursor::decode(&bytes, snapshot, &first, None).unwrap(),
        cursor
    );
    assert!(matches!(
        q::Cursor::decode(&bytes, snapshot, &changed, None),
        Err(q::QueryError::CursorQueryMismatch)
    ));
    let request = q::PageRequest::new(1).unwrap().after(cursor);
    assert!(matches!(
        chessdb_exec::query::PageCollector::new(snapshot, &changed, &request),
        Err(q::QueryError::CursorQueryMismatch)
    ));
}

#[test]
fn extension_metadata_does_not_inflate_builtin_query_nodes() {
    use chessdb::{
        extension::Predicate,
        query::{PositionSearch, RecordAtom},
    };
    use std::mem::{align_of, size_of};
    // Internal representation budget, not an ABI promise. Extensions are
    // cold query data; they should fit within the existing built-in variants.
    assert!(size_of::<Predicate>() <= size_of::<PositionSearch>());
    assert!(size_of::<RecordAtom>() <= size_of::<PositionSearch>() + align_of::<RecordAtom>());
}
