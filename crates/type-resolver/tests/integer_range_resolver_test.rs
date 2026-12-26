//! Port of IntegerRangeResolverTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/IntegerRangeResolverTest.php

#![expect(
    clippy::unwrap_used,
    reason = "test helpers may panic, as test functions may"
)]

use php2rs_phpdocumentor_type_resolver::{Context, Type, TypeResolver};

fn resolve(ty: &str) -> Type {
    TypeResolver::default()
        .resolve(ty, Some(&Context::new("", Vec::new())))
        .unwrap()
}

/// The class of the exception, and whether its message contains
/// `message` (as `expectExceptionMessage()` checks).
fn resolve_error(ty: &str, message: &str) -> (String, bool) {
    let error = TypeResolver::default()
        .resolve(ty, Some(&Context::new("", Vec::new())))
        .unwrap_err();
    (error.class, error.message.to_string().contains(message))
}

#[test]
fn testResolvingIntRange() {
    let resolved_type = resolve("int<-5, 5>");

    assert!(resolved_type.instance_of("IntegerRange"));
    assert_eq!(resolved_type.to_string(), "int<-5, 5>");
    let Type::IntegerRange {
        min_value,
        max_value,
    } = &resolved_type
    else {
        unreachable!()
    };
    assert_eq!(min_value, "-5");
    assert_eq!(max_value, "5");
}

#[test]
fn testResolvingIntRangeWithKeywords() {
    let resolved_type = resolve("int<min,max>");

    assert!(resolved_type.instance_of("IntegerRange"));
    assert_eq!(resolved_type.to_string(), "int<min, max>");
    let Type::IntegerRange {
        min_value,
        max_value,
    } = &resolved_type
    else {
        unreachable!()
    };
    assert_eq!(min_value, "min");
    assert_eq!(max_value, "max");
}

#[test]
fn testResolvingIntRangeErrorMissingMaxValue() {
    assert_eq!(
        resolve_error("int<min,>", "int<min,max> has not the correct format"),
        ("RuntimeException".to_owned(), true)
    );
}

#[test]
fn testResolvingIntRangeErrorMisingMinValue() {
    assert_eq!(
        resolve_error(
            "int<,max>",
            "Unexpected token \",\", expected type at offset 4"
        ),
        ("RuntimeException".to_owned(), true)
    );
}

#[test]
fn testResolvingIntRangeErrorMisingComma() {
    assert_eq!(
        resolve_error("int<min|max>", "int<min,max> has not the correct format"),
        ("RuntimeException".to_owned(), true)
    );
}

#[test]
fn testResolvingIntRangeErrorMissingEnd() {
    assert_eq!(
        resolve_error(
            "int<min,max",
            "Unexpected token \"\", expected '>' at offset 11"
        ),
        ("RuntimeException".to_owned(), true)
    );
}
