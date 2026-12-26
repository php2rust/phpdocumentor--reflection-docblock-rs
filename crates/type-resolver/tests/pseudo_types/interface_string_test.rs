//! Port of InterfaceStringTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/InterfaceStringTest.php

use php2rs_phpdocumentor_type_resolver::Type;
use rstest::rstest;

use crate::common::object;

#[test]
fn testCreate() {
    let generic_type = object("\\Foo\\Bar");
    let ty = Type::InterfaceString(Some(Box::new(generic_type.clone())));

    let Type::InterfaceString(Some(actual)) = &ty else {
        unreachable!()
    };
    assert_eq!(actual.as_ref(), &generic_type);
    assert_eq!(ty.underlying_type(), Some(Type::String));
}

#[rstest]
#[case::generic_interface_string(Type::InterfaceString(None), "interface-string")]
#[case::typed_interface_string(
    Type::InterfaceString(Some(Box::new(object("\\Foo\\Bar")))),
    "interface-string<\\Foo\\Bar>"
)]
#[case::more_than_one_class(
    Type::InterfaceString(Some(Box::new(Type::compound(vec![object("\\Foo\\Bar"), object("\\Foo\\Barrr")])))),
    "interface-string<\\Foo\\Bar|\\Foo\\Barrr>"
)]
fn testToString(#[case] ty: Type, #[case] expected_string: &str) {
    assert_eq!(ty.to_string(), expected_string);
}
