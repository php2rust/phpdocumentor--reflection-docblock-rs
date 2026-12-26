//! Port of NegativeIntegerTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/NegativeIntegerTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testCreate() {
    let ty = Type::NegativeInteger;

    assert_eq!(ty.underlying_type(), Some(Type::Integer));
}

#[test]
fn testToString() {
    assert_eq!(Type::NegativeInteger.to_string(), "negative-int");
}
