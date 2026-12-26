//! Port of StringValueTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/StringValueTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testCreate() {
    let value = "abcdef";
    let ty = Type::StringValue(value.to_owned());

    let Type::StringValue(actual) = &ty else {
        unreachable!()
    };
    assert_eq!(actual, value);
    assert_eq!(ty.underlying_type(), Some(Type::String));
}

#[test]
fn testToString() {
    assert_eq!(Type::StringValue("abcd".to_owned()).to_string(), "\"abcd\"");
}
