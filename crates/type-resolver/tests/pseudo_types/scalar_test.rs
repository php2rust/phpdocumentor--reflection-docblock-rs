//! Port of ScalarTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/ScalarTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testCreate() {
    let ty = Type::Scalar;
    let expected_underlying_type = Type::compound(vec![
        Type::String,
        Type::Integer,
        Type::Float,
        Type::Boolean,
    ]);

    assert_eq!(ty.underlying_type(), Some(expected_underlying_type));
}

#[test]
fn testToString() {
    let ty = Type::Scalar;

    assert_eq!(ty.to_string(), "scalar");
}
