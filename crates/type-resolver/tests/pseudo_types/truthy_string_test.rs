//! Port of TruthyStringTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/TruthyStringTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testCreate() {
    let ty = Type::TruthyString;

    assert_eq!(ty.underlying_type(), Some(Type::String));
}

#[test]
fn testToString() {
    assert_eq!(Type::TruthyString.to_string(), "truthy-string");
}
