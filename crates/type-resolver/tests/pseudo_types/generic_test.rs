//! Port of GenericTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/GenericTest.php

use php2rs_phpdocumentor_type_resolver::Type;
use rstest::rstest;

use crate::common::{fqsen, object};

#[test]
fn testCreate() {
    let fqsen = fqsen("\\Foo\\Bar");
    let types = vec![object("\\Foo\\SomeClass"), Type::list(Some(Type::Integer))];
    let ty = Type::generic(Some(fqsen.clone()), types.clone()).unwrap();

    assert_eq!(ty.get_fqsen(), Some(&fqsen));
    let Type::Generic { types: actual, .. } = &ty else {
        unreachable!()
    };
    assert_eq!(actual, &types);
}

#[rstest]
#[case::without_fqsen("object<string>", Type::generic(None, vec![Type::String]).unwrap())]
#[case::collection_without_key(
    "\\ArrayObject<string>",
    Type::generic(Some(fqsen("\\ArrayObject")), vec![Type::String]).unwrap()
)]
#[case::collection_with_key(
    "\\ArrayObject<string[], \\Iterator>",
    Type::generic(
        Some(fqsen("\\ArrayObject")),
        vec![Type::array(Some(Type::String), None), object("\\Iterator")],
    )
    .unwrap()
)]
#[case::more_than_two_generics(
    "\\MyClass<\\T, \\SomeClassSecond, \\SomeClassThird>",
    Type::generic(
        Some(fqsen("\\MyClass")),
        vec![object("\\T"), object("\\SomeClassSecond"), object("\\SomeClassThird")],
    )
    .unwrap()
)]
fn testToString(#[case] expected_result: &str, #[case] ty: Type) {
    assert_eq!(ty.to_string(), expected_result);
}
