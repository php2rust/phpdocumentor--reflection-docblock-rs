//! Port of IntegerValueTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/IntegerValueTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testCreate() {
    let ty = Type::IntegerValue(12);

    assert_eq!(ty, Type::IntegerValue(12));
    assert_eq!(ty.underlying_type(), Some(Type::Integer));
}

#[test]
fn testToString() {
    assert_eq!(Type::IntegerValue(12).to_string(), "12");
}
