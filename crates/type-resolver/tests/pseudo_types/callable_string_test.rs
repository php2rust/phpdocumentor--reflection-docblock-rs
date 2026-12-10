//! Port of CallableStringTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/CallableStringTest.php

use type_resolver::Type;

#[test]
fn testCreate() {
    let ty = Type::CallableString;

    assert_eq!(ty.underlying_type(), Some(Type::String));
}

#[test]
fn testToString() {
    assert_eq!(Type::CallableString.to_string(), "callable-string");
}
