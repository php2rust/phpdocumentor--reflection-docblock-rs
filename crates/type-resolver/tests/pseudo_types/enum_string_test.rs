//! Port of EnumStringTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/EnumStringTest.php

use php2rs_phpdocumentor_type_resolver::Type;
use rstest::rstest;

use crate::common::object;

#[test]
fn testCreate() {
    let generic_type = object("\\Foo\\Bar");
    let ty = Type::EnumString(Some(Box::new(generic_type.clone())));

    let Type::EnumString(Some(actual)) = &ty else {
        unreachable!()
    };
    assert_eq!(actual.as_ref(), &generic_type);
    assert_eq!(ty.underlying_type(), Some(Type::String));
}

#[rstest]
#[case::basic(Type::EnumString(None), "enum-string")]
#[case::with_generics(
    Type::EnumString(Some(Box::new(object("\\Foo\\Bar")))),
    "enum-string<\\Foo\\Bar>"
)]
#[case::more_than_one_enum(
    Type::EnumString(Some(Box::new(Type::compound(vec![object("\\Foo\\Bar"), object("\\Foo\\Barrr")])))),
    "enum-string<\\Foo\\Bar|\\Foo\\Barrr>"
)]
fn testToString(#[case] ty: Type, #[case] expected_string: &str) {
    assert_eq!(ty.to_string(), expected_string);
}
