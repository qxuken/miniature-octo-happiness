//! Runtime probes for emitted code using a deliberately tiny independent trait
//! implementation. Real engine compatibility/convergence is covered by tests/crdt
//! and the typed crate's model tests; this isolates field order and propagation.
use std::cell::RefCell;
use weekend_db_macros::{Record, Resolution};

mod record {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/record.rs"));
}

mod api {
    #[derive(Debug, PartialEq, Eq)]
    pub enum Error {
        Buffer,
        Corrupt,
        Conflict,
    }
    pub type Result<T> = std::result::Result<T, Error>;
    pub mod crdt {
        pub type Actor = u8;
        pub trait Resolution {
            fn resolve_fields(&mut self, actor: Actor) -> super::Result<()>;
        }
        pub trait Record: Copy + Default + Eq {
            const KEY: &'static [u8];
            const FORMAT: &'static [u8; 8];
            const SIZE: usize;
            fn encode(self, bytes: &mut [u8]) -> super::Result<()>;
            fn decode(bytes: &[u8]) -> super::Result<Self>;
            fn merge(&mut self, other: Self);
            fn check_peer(self, incoming: Self, actor: Actor) -> super::Result<()>;
            fn resolve_conflicts(&mut self, _: Actor) -> super::Result<()> {
                Ok(())
            }
        }
    }
}
use api::crdt::{Record as _, Resolution as _};
thread_local! { static CALLS: RefCell<Vec<(&'static str,u8)>> = const {RefCell::new(Vec::new())}; }
fn call(op: &'static str, id: u8) {
    CALLS.with(|calls| calls.borrow_mut().push((op, id)));
}
fn calls() -> Vec<(&'static str, u8)> {
    CALLS.with(|calls| std::mem::take(&mut *calls.borrow_mut()))
}
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
struct Byte<const ID: u8>(u8);
impl<const ID: u8> api::crdt::Record for Byte<ID> {
    const KEY: &'static [u8] = b"byte";
    const FORMAT: &'static [u8; 8] = b"BYTE0001";
    const SIZE: usize = 1;
    fn encode(self, bytes: &mut [u8]) -> api::Result<()> {
        call("encode", ID);
        if self.0 == 250 {
            return Err(api::Error::Conflict);
        }
        bytes[0] = self.0;
        Ok(())
    }
    fn decode(bytes: &[u8]) -> api::Result<Self> {
        call("decode", ID);
        if bytes[0] == 251 {
            return Err(api::Error::Corrupt);
        }
        Ok(Self(bytes[0]))
    }
    fn merge(&mut self, other: Self) {
        call("merge", ID);
        self.0 = self.0.max(other.0);
    }
    fn check_peer(self, incoming: Self, actor: u8) -> api::Result<()> {
        call("check", ID);
        assert_eq!(actor, 7);
        if incoming.0 == 252 {
            Err(api::Error::Conflict)
        } else {
            Ok(())
        }
    }
}
impl<const ID: u8> api::crdt::Resolution for Byte<ID> {
    fn resolve_fields(&mut self, actor: u8) -> api::Result<()> {
        call("resolve", ID);
        if self.0 == 253 {
            return Err(api::Error::Conflict);
        }
        self.0 = actor;
        Ok(())
    }
}
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Record, Resolution)]
#[record(crate="crate::api", key=b"composite",format=b"ORDER001",fields(second,first,ignored),resolve=AUTO)]
#[resolution(crate = "crate::api")]
struct Composite<const AUTO: bool> {
    #[resolve]
    first: Byte<1>,
    #[resolve]
    second: Byte<2>,
    ignored: Byte<3>,
}
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Record)]
#[record(crate = "crate::api", key = b"empty", format = b"EMPTY001", fields())]
struct Empty {}

#[test]
fn declaration_order_is_independent_of_the_explicit_record_wire_order() {
    // Use the declaration exercised by the byte and call-order oracle below.
    let file = syn::parse_file(include_str!("generated.rs")).unwrap();
    let composite = file
        .items
        .into_iter()
        .find_map(|item| match item {
            syn::Item::Struct(s) if s.ident == "Composite" => Some(s),
            _ => None,
        })
        .unwrap();
    let expand = |s: syn::ItemStruct| record::expand(s.into()).unwrap().to_string();
    let expected = expand(composite.clone());
    let fields: Vec<_> = composite.fields.iter().collect();
    assert_eq!(fields.len(), 3);
    for order in [[0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
        let mut reordered = composite.clone();
        for (field, index) in reordered.fields.iter_mut().zip(order) {
            *field = fields[index].clone();
        }
        assert_eq!(expand(reordered), expected, "{order:?}");
    }
    let mut different = composite;
    let attr = different
        .attrs
        .iter_mut()
        .find(|a| a.path().is_ident("record"))
        .unwrap();
    *attr = syn::parse_quote!(#[record(crate="crate::api", key=b"composite",
        format=b"ORDER001",fields(first,second,ignored),resolve=AUTO)]);
    assert_ne!(expand(different), expected);
}

#[test]
fn emitted_codec_has_explicit_wire_order_and_exact_length_guards() {
    let value = Composite::<true> {
        first: Byte(1),
        second: Byte(2),
        ignored: Byte(3),
    };
    assert_eq!(Composite::<true>::KEY, b"composite");
    assert_eq!(Composite::<true>::FORMAT, b"ORDER001");
    assert_eq!(Composite::<true>::SIZE, 3);
    for size in [0, 2, 4] {
        let mut bytes = vec![99; size];
        assert_eq!(value.encode(&mut bytes), Err(api::Error::Buffer));
        assert_eq!(bytes, vec![99; size]);
        assert_eq!(Composite::<true>::decode(&bytes), Err(api::Error::Corrupt));
        assert!(calls().is_empty());
    }
    let mut bytes = [0; 3];
    value.encode(&mut bytes).unwrap();
    assert_eq!(bytes, [2, 1, 3]);
    assert_eq!(calls(), [("encode", 2), ("encode", 1), ("encode", 3)]);
    assert_eq!(Composite::<true>::decode(&bytes), Ok(value));
    assert_eq!(calls(), [("decode", 2), ("decode", 1), ("decode", 3)]);
    let mut merged = Composite::<true>::default();
    merged.merge(value);
    assert_eq!(merged, value);
    assert_eq!(calls(), [("merge", 2), ("merge", 1), ("merge", 3)]);
    merged.check_peer(value, 7).unwrap();
    assert_eq!(calls(), [("check", 2), ("check", 1), ("check", 3)]);
    Empty {}.encode(&mut []).unwrap();
    assert_eq!(Empty::decode(&[]), Ok(Empty {}));
    let mut excess = [99];
    assert_eq!(Empty {}.encode(&mut excess), Err(api::Error::Buffer));
    assert_eq!(excess, [99]);
    assert_eq!(Empty::decode(&excess), Err(api::Error::Corrupt));
    assert!(calls().is_empty());
}
#[test]
fn emitted_calls_stop_at_the_first_field_error() {
    let record = |[second, first, ignored]: [u8; 3]| Composite::<true> {
        first: Byte(first),
        second: Byte(second),
        ignored: Byte(ignored),
    };
    let good = [2, 1, 3];
    for failed in 0..3 {
        let mut input = good;
        let mut bytes = [99; 3];
        let expected = |op| {
            [2, 1, 3][..=failed]
                .iter()
                .map(|&id| (op, id))
                .collect::<Vec<_>>()
        };

        input[failed] = 250;
        assert_eq!(record(input).encode(&mut bytes), Err(api::Error::Conflict));
        assert_eq!(&bytes[..failed], &good[..failed]);
        assert_eq!(&bytes[failed..], &[99; 3][failed..]);
        assert_eq!(calls(), expected("encode"));

        input[failed] = 251;
        assert_eq!(Composite::<true>::decode(&input), Err(api::Error::Corrupt));
        assert_eq!(calls(), expected("decode"));

        input[failed] = 252;
        assert_eq!(
            record(good).check_peer(record(input), 7),
            Err(api::Error::Conflict)
        );
        assert_eq!(calls(), expected("check"));
    }
}

#[test]
fn resolution_stops_at_each_selected_field_and_preserves_the_suffix() {
    for automatic in [false, true] {
        for failed in [1, 2] {
            let mut value = Composite::<true> {
                first: Byte(if failed == 1 { 253 } else { 1 }),
                second: Byte(253),
                ignored: Byte(253),
            };
            let result = if automatic {
                value.resolve_conflicts(7)
            } else {
                value.resolve_fields(7)
            };
            assert_eq!(result, Err(api::Error::Conflict));
            assert_eq!(value.first.0, if failed == 1 { 253 } else { 7 });
            assert_eq!(value.second.0, 253);
            assert_eq!(value.ignored.0, 253);
            assert_eq!(calls(), &[("resolve", 1), ("resolve", 2)][..failed]);
        }
    }
}
#[test]
fn automatic_resolution_flag_and_field_selection_are_independent() {
    let mut enabled = Composite::<true>::default();
    enabled.resolve_conflicts(7).unwrap();
    assert_eq!(enabled.first.0, 7);
    assert_eq!(enabled.second.0, 7);
    assert_eq!(enabled.ignored.0, 0);
    assert_eq!(calls(), [("resolve", 1), ("resolve", 2)]);
    let mut disabled = Composite::<false>::default();
    disabled.resolve_conflicts(7).unwrap();
    assert_eq!(disabled, Composite::<false>::default());
    assert!(calls().is_empty());
    Empty {}.resolve_conflicts(7).unwrap();
    assert!(calls().is_empty());
}
