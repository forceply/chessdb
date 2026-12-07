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
