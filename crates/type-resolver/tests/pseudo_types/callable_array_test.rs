//! Port of CallableArrayTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/CallableArrayTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testCreate() {
    let ty = Type::CallableArray;

    assert_eq!(
        ty.underlying_type(),
        Some(Type::array(Some(Type::Mixed), Some(Type::Integer)))
    );
    assert_eq!(ty.get_value_type(), Some(Type::Mixed));
    assert_eq!(ty.get_key_type(), Some(Type::Integer));
}

#[test]
fn testToString() {
    assert_eq!(Type::CallableArray.to_string(), "callable-array");
}
