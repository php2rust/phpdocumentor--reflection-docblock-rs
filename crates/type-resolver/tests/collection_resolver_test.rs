//! Port of CollectionResolverTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/CollectionResolverTest.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_type_resolver::{Context, Type, TypeResolver};

use crate::common::object;

fn resolve(ty: &str) -> Result<Type, Thrown> {
    TypeResolver::default().resolve(ty, Some(&Context::new("", Vec::new())))
}

fn generic_types(ty: &Type) -> &[Type] {
    let Type::Generic { types, .. } = ty else {
        unreachable!()
    };
    types
}

#[test]
fn testResolvingCollection() {
    let resolved_type = resolve("ArrayObject<string>").unwrap();

    assert!(resolved_type.instance_of("Generic"));
    assert_eq!(resolved_type.to_string(), "\\ArrayObject<string>");
    assert_eq!(
        resolved_type.get_fqsen().unwrap().to_string(),
        "\\ArrayObject"
    );
    assert_eq!(generic_types(&resolved_type), [Type::String]);
}

#[test]
fn testResolvingCollectionWithKeyType() {
    let resolved_type = resolve("ArrayObject<string[],Iterator>").unwrap();

    assert!(resolved_type.instance_of("Generic"));
    assert_eq!(
        resolved_type.to_string(),
        "\\ArrayObject<string[], \\Iterator>"
    );
    assert_eq!(
        resolved_type.get_fqsen().unwrap().to_string(),
        "\\ArrayObject"
    );
    let types = generic_types(&resolved_type);
    assert_eq!(types[0], Type::array(Some(Type::String), None));
    assert_eq!(types[1], object("\\Iterator"));
}

#[test]
fn testResolvingArrayCollection() {
    let resolved_type = resolve("array<string>").unwrap();

    assert!(resolved_type.instance_of("Array_"));
    assert_eq!(resolved_type.to_string(), "string[]");
    assert!(
        resolved_type
            .get_value_type()
            .unwrap()
            .instance_of("String_")
    );
    assert!(
        resolved_type
            .get_key_type()
            .unwrap()
            .instance_of("Compound")
    );
}

#[test]
fn testResolvingArrayCollectionWithKey() {
    let resolved_type = resolve("array<string, object|array>").unwrap();

    assert!(resolved_type.instance_of("Array_"));
    assert_eq!(resolved_type.to_string(), "array<string, object|array>");
    assert!(resolved_type.get_key_type().unwrap().instance_of("String_"));
    assert!(
        resolved_type
            .get_value_type()
            .unwrap()
            .instance_of("Compound")
    );
}

#[test]
fn testResolvingArrayCollectionWithKeyAndWhitespace() {
    let resolved_type = resolve("array<string, object|array>").unwrap();

    assert!(resolved_type.instance_of("Array_"));
    assert_eq!(resolved_type.to_string(), "array<string, object|array>");
    assert!(resolved_type.get_key_type().unwrap().instance_of("String_"));
    assert!(
        resolved_type
            .get_value_type()
            .unwrap()
            .instance_of("Compound")
    );
}

#[test]
fn testResolvingCollectionOfCollection() {
    let resolved_type =
        resolve("ArrayObject<string|integer|double,ArrayObject<DateTime>>").unwrap();

    assert!(resolved_type.instance_of("Generic"));
    assert_eq!(
        resolved_type.to_string(),
        "\\ArrayObject<string|int|float, \\ArrayObject<\\DateTime>>"
    );
    assert_eq!(
        resolved_type.get_fqsen().unwrap().to_string(),
        "\\ArrayObject"
    );
    let types = generic_types(&resolved_type);
    assert_eq!(
        types[0],
        Type::compound(vec![Type::String, Type::Integer, Type::Float])
    );
    assert!(types[1].instance_of("Generic"));
    assert_eq!(types[1].get_fqsen().unwrap().to_string(), "\\ArrayObject");
    assert_eq!(generic_types(&types[1])[0], object("\\DateTime"));
}

#[test]
fn testGoodArrayCollectionKey() {
    let resolved_type = resolve("array<array-key, string>").unwrap();
    assert!(resolved_type.instance_of("Array_"));
    assert_eq!(resolved_type.to_string(), "array<array-key, string>");

    let resolved_type = resolve("array<class-string, string>").unwrap();
    assert!(resolved_type.instance_of("Array_"));
    assert_eq!(resolved_type.to_string(), "array<class-string, string>");
}

#[test]
fn testMissingStartCollection() {
    let error = resolve("<string>").unwrap_err();

    assert_eq!(error.class, "RuntimeException");
    // expectExceptionMessage() checks that the message contains the text.
    assert!(
        error
            .message
            .to_string()
            .contains("Unexpected token \"<\", expected type at offset 0")
    );
}

#[test]
fn testMissingEndCollection() {
    let error = resolve("ArrayObject<object|string").unwrap_err();

    assert_eq!(error.class, "RuntimeException");
    // expectExceptionMessage() checks that the message contains the text.
    assert!(
        error
            .message
            .to_string()
            .contains("Unexpected token \"\", expected '>' at offset 25")
    );
}

#[test]
fn testBadCollectionClass() {
    let error = resolve("string<integer>").unwrap_err();

    assert_eq!(error.class, "RuntimeException");
    assert_eq!(
        error.message.to_string(),
        "string is an unsupported generic"
    );
}

#[test]
fn testResolvingCollectionAsArray() {
    let resolved_type = resolve("array<string,float>").unwrap();

    assert!(resolved_type.instance_of("Array_"));
    assert_eq!(resolved_type.to_string(), "array<string, float>");
    assert!(
        resolved_type
            .get_value_type()
            .unwrap()
            .instance_of("Float_")
    );
    assert!(resolved_type.get_key_type().unwrap().instance_of("String_"));
}

#[test]
fn testResolvingList() {
    let resolved_type = resolve("list<string>").unwrap();

    assert!(resolved_type.instance_of("List_"));
    assert_eq!(resolved_type.to_string(), "list<string>");
    assert!(
        resolved_type
            .get_value_type()
            .unwrap()
            .instance_of("String_")
    );
    assert!(resolved_type.get_key_type().unwrap().instance_of("Integer"));
}

#[test]
fn testResolvingNonEmptyList() {
    let resolved_type = resolve("non-empty-list<string>").unwrap();

    assert!(resolved_type.instance_of("NonEmptyList"));
    assert_eq!(resolved_type.to_string(), "non-empty-list<string>");
    assert!(
        resolved_type
            .get_value_type()
            .unwrap()
            .instance_of("String_")
    );
    assert!(resolved_type.get_key_type().unwrap().instance_of("Integer"));
}

#[test]
fn testResolvingNullableArray() {
    let resolved_type = resolve("?array<int>").unwrap();

    assert!(resolved_type.instance_of("Nullable"));
    assert_eq!(resolved_type.to_string(), "?int[]");
}
