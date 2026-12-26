//! Port of NonDecimalIntStringTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/NonDecimalIntStringTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testCreate() {
    let ty = Type::NonDecimalIntString;

    assert_eq!(ty.underlying_type(), Some(Type::String));
}

#[test]
fn testToString() {
    assert_eq!(
        Type::NonDecimalIntString.to_string(),
        "non-decimal-int-string"
    );
}
