//! Port of ObjectShapeTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/ObjectShapeTest.php

use php2rs_phpdocumentor_type_resolver::Type;
use php2rs_phpdocumentor_type_resolver::types::ShapeItem;
use rstest::rstest;

#[test]
fn testCreate() {
    let item1 = ShapeItem::new(Some("foo"), Some(Type::True), false);
    let item2 = ShapeItem::new(Some("bar"), Some(Type::False), true);
    let object_shape = Type::ObjectShape(vec![item1.clone(), item2.clone()]);

    let Type::ObjectShape(items) = &object_shape else {
        unreachable!()
    };
    assert_eq!(items, &[item1, item2]);
    assert_eq!(object_shape.underlying_type(), Some(Type::Object(None)));
}

#[rstest]
#[case::with_keys(
    "object{foo: true, bar?: false}",
    Type::ObjectShape(vec![
        ShapeItem::new(Some("foo"), Some(Type::True), false),
        ShapeItem::new(Some("bar"), Some(Type::False), true),
    ])
)]
#[case::with_empty_keys(
    "object{true, false}",
    Type::ObjectShape(vec![
        ShapeItem::new(Some(""), Some(Type::True), false),
        ShapeItem::new(Some(""), Some(Type::False), false),
    ])
)]
#[case::without_keys(
    "object{true, false}",
    Type::ObjectShape(vec![
        ShapeItem::new(None, Some(Type::True), false),
        ShapeItem::new(None, Some(Type::False), false),
    ])
)]
fn testToString(#[case] expected_result: &str, #[case] object_shape: Type) {
    assert_eq!(object_shape.to_string(), expected_result);
}
