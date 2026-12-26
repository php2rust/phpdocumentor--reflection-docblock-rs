//! Port of FloatValueTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/FloatValueTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testCreate() {
    let value = 12.12;
    let ty = Type::FloatValue(value);

    let Type::FloatValue(actual) = ty else {
        unreachable!()
    };
    assert_eq!(actual.to_bits(), value.to_bits());
    assert_eq!(ty.underlying_type(), Some(Type::Float));
}

#[test]
fn testToString() {
    assert_eq!(Type::FloatValue(12.12).to_string(), "12.12");
}
