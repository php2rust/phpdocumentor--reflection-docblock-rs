//! Port of SelfTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/Types/SelfTest.php

use php2rs_phpdocumentor_type_resolver::Type;
use rstest::rstest;

use crate::common::object;

fn generic_types() -> Vec<Type> {
    vec![
        object("\\phpDocumentor\\FirstClass"),
        object("\\phpDocumentor\\SecondClass"),
        object("\\phpDocumentor\\ThirdClass"),
    ]
}

#[test]
fn testCreate() {
    let ty = Type::SelfType(generic_types());

    let Type::SelfType(actual) = &ty else {
        unreachable!()
    };
    assert_eq!(actual, &generic_types());
}

#[rstest]
#[case::basic("self", Type::SelfType(Vec::new()))]
#[case::with_generic(
    "self<\\phpDocumentor\\FirstClass, \\phpDocumentor\\SecondClass, \\phpDocumentor\\ThirdClass>",
    Type::SelfType(generic_types())
)]
fn testToString(#[case] expected_result: &str, #[case] ty: Type) {
    assert_eq!(ty.to_string(), expected_result);
}
