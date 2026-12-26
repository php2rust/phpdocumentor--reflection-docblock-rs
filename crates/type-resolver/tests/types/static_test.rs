//! Port of StaticTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/Types/StaticTest.php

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
    let ty = Type::Static(generic_types());

    let Type::Static(actual) = &ty else {
        unreachable!()
    };
    assert_eq!(actual, &generic_types());
}

#[rstest]
#[case::basic("static", Type::Static(Vec::new()))]
#[case::with_generic(
    "static<\\phpDocumentor\\FirstClass, \\phpDocumentor\\SecondClass, \\phpDocumentor\\ThirdClass>",
    Type::Static(generic_types())
)]
fn testToString(#[case] expected_result: &str, #[case] ty: Type) {
    assert_eq!(ty.to_string(), expected_result);
}
