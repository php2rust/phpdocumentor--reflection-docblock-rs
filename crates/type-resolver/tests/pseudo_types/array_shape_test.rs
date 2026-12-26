//! Port of ArrayShapeTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/ArrayShapeTest.php

use php2rs_phpdocumentor_type_resolver::Type;
use php2rs_phpdocumentor_type_resolver::types::ShapeItem;
use rstest::rstest;

#[test]
fn testCreate() {
    let item1 = ShapeItem::new(Some("foo"), Some(Type::True), false);
    let item2 = ShapeItem::new(Some("bar"), Some(Type::False), true);
    let array_shape = Type::ArrayShape(vec![item1.clone(), item2.clone()]);

    let Type::ArrayShape(items) = &array_shape else {
        unreachable!()
    };
    assert_eq!(items, &[item1, item2]);
    assert_eq!(
        array_shape.underlying_type(),
        Some(Type::array(Some(Type::Mixed), Some(Type::ArrayKey)))
    );
}

#[rstest]
#[case::with_keys(
    "array{foo: true, bar?: false}",
    Type::ArrayShape(vec![
        ShapeItem::new(Some("foo"), Some(Type::True), false),
        ShapeItem::new(Some("bar"), Some(Type::False), true),
    ])
)]
#[case::with_empty_keys(
    "array{true, false}",
    Type::ArrayShape(vec![
        ShapeItem::new(Some(""), Some(Type::True), false),
        ShapeItem::new(Some(""), Some(Type::False), false),
    ])
)]
#[case::without_keys(
    "array{true, false}",
    Type::ArrayShape(vec![
        ShapeItem::new(None, Some(Type::True), false),
        ShapeItem::new(None, Some(Type::False), false),
    ])
)]
fn testToString(#[case] expected_result: &str, #[case] array_shape: Type) {
    assert_eq!(array_shape.to_string(), expected_result);
}
