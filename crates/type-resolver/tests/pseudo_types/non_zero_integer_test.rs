//! Port of NonZeroIntegerTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/NonZeroIntegerTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testCreate() {
    let ty = Type::NonZeroInteger;

    assert_eq!(ty.underlying_type(), Some(Type::Integer));
}

#[test]
fn testToString() {
    assert_eq!(Type::NonZeroInteger.to_string(), "non-zero-int");
}
