//! Port of NonFalsyStringTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/NonFalsyStringTest.php

use type_resolver::Type;

#[test]
fn testCreate() {
    let ty = Type::NonFalsyString;

    assert_eq!(ty.underlying_type(), Some(Type::String));
}

#[test]
fn testToString() {
    assert_eq!(Type::NonFalsyString.to_string(), "non-falsy-string");
}
