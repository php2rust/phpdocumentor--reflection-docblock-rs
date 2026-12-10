//! Port of ListShapeTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/ListShapeTest.php

use type_resolver::Type;
use type_resolver::types::ShapeItem;

#[test]
fn testToString() {
    let ty = Type::ListShape(vec![ShapeItem::new(
        None,
        Some(Type::IntegerValue(1)),
        false,
    )]);

    assert_eq!(ty.to_string(), "list{1}");
}
