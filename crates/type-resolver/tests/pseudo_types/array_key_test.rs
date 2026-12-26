//! Port of ArrayKeyTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/ArrayKeyTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testCreate() {
    let ty = Type::ArrayKey;

    assert_eq!(
        ty.underlying_type(),
        Some(Type::compound(vec![Type::String, Type::Integer]))
    );
}

#[test]
fn testToString() {
    assert_eq!(Type::ArrayKey.to_string(), "array-key");
}

#[test]
fn testArrayKeyCanBeIterated() {
    let types = ["String_", "Integer"];
    let parts = Type::ArrayKey.aggregated_types().unwrap();
    for (index, ty) in parts.iter().enumerate() {
        assert!(ty.instance_of(types[index]));
    }
}
