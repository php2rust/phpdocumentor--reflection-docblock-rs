//! Port of NonEmptyLowercaseStringTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/NonEmptyLowercaseStringTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testCreate() {
    let ty = Type::NonEmptyLowercaseString;

    assert_eq!(ty.underlying_type(), Some(Type::String));
}

#[test]
fn testToString() {
    assert_eq!(
        Type::NonEmptyLowercaseString.to_string(),
        "non-empty-lowercase-string"
    );
}
