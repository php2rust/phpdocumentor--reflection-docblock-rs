//! Port of CompoundTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/Types/CompoundTest.php

#![expect(
    clippy::unwrap_used,
    reason = "test helpers may panic, as test functions may"
)]

use php2rs_phpdocumentor_type_resolver::Type;
use php2rs_phpdocumentor_type_resolver::types::{aggregated_contains, aggregated_get};

fn parts(ty: &Type) -> Vec<Type> {
    ty.aggregated_types().unwrap()
}

#[test]
fn testCompoundGetType() {
    let integer = Type::Integer;

    assert_eq!(
        aggregated_get(&parts(&Type::compound(vec![integer.clone()])), 0),
        Some(&integer)
    );
}

#[test]
fn testCompoundGetNotExistingType() {
    assert_eq!(aggregated_get(&parts(&Type::compound(Vec::new())), 0), None);
}

#[test]
fn testCompoundHasIndex() {
    assert!(aggregated_get(&parts(&Type::compound(vec![Type::Integer])), 0).is_some());
}

#[test]
fn testCompoundDoesNotHasIndex() {
    assert!(aggregated_get(&parts(&Type::compound(Vec::new())), 0).is_none());
}

#[test]
fn testCompoundContainsType() {
    assert!(aggregated_contains(
        &parts(&Type::compound(vec![Type::Integer])),
        &Type::Integer
    ));
}

#[test]
fn testCompoundDoesNotContainType() {
    assert!(!aggregated_contains(
        &parts(&Type::compound(vec![Type::Integer])),
        &Type::String
    ));
}

#[test]
fn testToString() {
    assert_eq!(
        Type::compound(vec![Type::Integer, Type::Boolean]).to_string(),
        "int|bool"
    );
}

#[test]
fn testCompoundDoesNotContainDuplicates() {
    let compound = Type::compound(vec![Type::Integer, Type::Integer, Type::Boolean]);

    assert_eq!(parts(&compound).len(), 2);
    assert_eq!(compound.to_string(), "int|bool");
}

#[test]
fn testCompoundCanBeIterated() {
    let types = vec![Type::Integer, Type::Boolean];
    for (index, ty) in parts(&Type::compound(types.clone())).iter().enumerate() {
        assert_eq!(ty, &types[index]);
    }
}

#[test]
fn testCompoundIsMergedWithCompound() {
    let compound = Type::compound(vec![
        Type::Integer,
        Type::compound(vec![Type::Integer, Type::Boolean]),
    ]);

    assert_eq!(parts(&compound).len(), 2);
    assert_eq!(compound.to_string(), "int|bool");
}

#[test]
fn testCompoundIsMergedOnMergedWithIntersection() {
    let compound = Type::compound(vec![
        Type::Integer,
        Type::intersection(vec![Type::Integer, Type::Boolean]),
    ]);

    assert_eq!(parts(&compound).len(), 2);
    assert_eq!(compound.to_string(), "int|int&bool");
}
