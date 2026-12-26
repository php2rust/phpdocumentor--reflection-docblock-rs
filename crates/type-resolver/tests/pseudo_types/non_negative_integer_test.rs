//! Port of NonNegativeIntegerTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/NonNegativeIntegerTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testCreate() {
    let ty = Type::NonNegativeInteger;

    assert_eq!(ty.underlying_type(), Some(Type::Integer));
}

#[test]
fn testToString() {
    assert_eq!(Type::NonNegativeInteger.to_string(), "non-negative-int");
}
