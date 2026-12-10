//! Port of PositiveIntegerTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/PositiveIntegerTest.php

use type_resolver::Type;

#[test]
fn testCreate() {
    let ty = Type::PositiveInteger;

    assert_eq!(ty.underlying_type(), Some(Type::Integer));
}

#[test]
fn testToString() {
    assert_eq!(Type::PositiveInteger.to_string(), "positive-int");
}
