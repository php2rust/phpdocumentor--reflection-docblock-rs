//! Port of StringValueTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/StringValueTest.php

use php2rs_phpdocumentor_type_resolver::{Type, TypeResolver};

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
fn testEscapedValueRoundTrip() {
    let value = Type::StringValue("a\"b\\next\nline".to_owned());

    assert_eq!(value.to_string(), r#""a\"b\\next\nline""#);
    assert_eq!(
        TypeResolver::default().resolve(&value.to_string(), None),
        Ok(value)
    );
}

#[test]
fn testToString() {
    assert_eq!(Type::StringValue("abcd".to_owned()).to_string(), "\"abcd\"");
}
