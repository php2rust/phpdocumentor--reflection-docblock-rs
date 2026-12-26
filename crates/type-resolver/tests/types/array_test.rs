//! Port of ArrayTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/Types/ArrayTest.php

use php2rs_phpdocumentor_type_resolver::Type;
use php2rs_phpdocumentor_type_resolver::types::ShapeItem;
use rstest::rstest;

use crate::common::object;

#[test]
fn testCreateWithoutParams() {
    let ty = Type::array(None, None);

    assert_eq!(ty.get_original_key_type(), None);
    assert_eq!(ty.get_original_value_type(), None);
    assert_eq!(
        ty.get_key_type(),
        Some(Type::compound(vec![Type::String, Type::Integer]))
    );
    assert_eq!(ty.get_value_type(), Some(Type::Mixed));
}

#[test]
fn testCreateWithParams() {
    let value_type = object("\\phpDocumentor\\Foo\\Bar");
    let key_type = Type::compound(vec![Type::String, Type::Integer]);
    let ty = Type::array(Some(value_type.clone()), Some(key_type.clone()));

    assert_eq!(ty.get_original_key_type(), Some(key_type.clone()));
    assert_eq!(ty.get_original_value_type(), Some(value_type.clone()));
    assert_eq!(ty.get_key_type(), Some(key_type));
    assert_eq!(ty.get_value_type(), Some(value_type));
}

#[rstest]
#[case::simple_array(Type::array(None, None), "array")]
#[case::array_of_mixed(Type::array(Some(Type::Mixed), None), "mixed[]")]
#[case::array_of_single_type(Type::array(Some(Type::String), None), "string[]")]
#[case::multidimensional_array(
    Type::array(Some(Type::array(Some(Type::String), None)), None),
    "string[][]"
)]
#[case::array_of_compound_type(
    Type::array(Some(Type::compound(vec![Type::Integer, Type::String])), None),
    "array<int|string>"
)]
#[case::array_with_key_type(
    Type::array(Some(Type::String), Some(Type::Integer)),
    "array<int, string>"
)]
#[case::array_of_array_shapes(
    Type::array(
        Some(Type::ArrayShape(vec![
            ShapeItem::new(Some("foo"), Some(Type::String), false),
            ShapeItem::new(Some("bar"), Some(Type::Integer), false),
        ])),
        None,
    ),
    "array<array{foo: string, bar: int}>"
)]
#[case::array_of_object_shapes(
    Type::array(
        Some(Type::ObjectShape(vec![
            ShapeItem::new(Some("foo"), Some(Type::String), false),
            ShapeItem::new(Some("bar"), Some(Type::Integer), false),
        ])),
        None,
    ),
    "array<object{foo: string, bar: int}>"
)]
fn testToString(#[case] array: Type, #[case] expected_string: &str) {
    assert_eq!(array.to_string(), expected_string);
}
