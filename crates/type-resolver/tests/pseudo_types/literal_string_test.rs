//! Port of LiteralStringTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/LiteralStringTest.php

use type_resolver::Type;

#[test]
fn testCreate() {
    let ty = Type::LiteralString;

    assert_eq!(ty.underlying_type(), Some(Type::String));
}

#[test]
fn testToString() {
    assert_eq!(Type::LiteralString.to_string(), "literal-string");
}
