//! Port of ClassStringTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/ClassStringTest.php

use php2rs_phpdocumentor_type_resolver::Type;
use rstest::rstest;

use crate::common::object;

#[test]
fn testCreate() {
    let generic_type = object("\\Foo\\Bar");
    let ty = Type::ClassString(Some(Box::new(generic_type.clone())));

    let Type::ClassString(Some(actual)) = &ty else {
        unreachable!()
    };
    assert_eq!(actual.as_ref(), &generic_type);
    assert_eq!(ty.underlying_type(), Some(Type::String));
}

#[rstest]
#[case::generic_class_string(Type::ClassString(None), "class-string")]
#[case::typed_class_string(
    Type::ClassString(Some(Box::new(object("\\Foo\\Bar")))),
    "class-string<\\Foo\\Bar>"
)]
#[case::more_than_one_class(
    Type::ClassString(Some(Box::new(Type::compound(vec![object("\\Foo\\Bar"), object("\\Foo\\Barrr")])))),
    "class-string<\\Foo\\Bar|\\Foo\\Barrr>"
)]
fn testToString(#[case] ty: Type, #[case] expected_string: &str) {
    assert_eq!(ty.to_string(), expected_string);
}
