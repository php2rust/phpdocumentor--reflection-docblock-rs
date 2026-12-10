//! Port of DecimalIntStringTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/DecimalIntStringTest.php

use type_resolver::Type;

#[test]
fn testCreate() {
    let ty = Type::DecimalIntString;

    assert_eq!(ty.underlying_type(), Some(Type::String));
}

#[test]
fn testToString() {
    assert_eq!(Type::DecimalIntString.to_string(), "decimal-int-string");
}
