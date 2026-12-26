//! Port of NonPositiveIntegerTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/NonPositiveIntegerTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testCreate() {
    let ty = Type::NonPositiveInteger;

    assert_eq!(ty.underlying_type(), Some(Type::Integer));
}

#[test]
fn testToString() {
    assert_eq!(Type::NonPositiveInteger.to_string(), "non-positive-int");
}
