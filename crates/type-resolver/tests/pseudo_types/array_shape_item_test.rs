//! Port of ArrayShapeItemTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/ArrayShapeItemTest.php

use php2rs_phpdocumentor_type_resolver::Type;
use php2rs_phpdocumentor_type_resolver::types::ShapeItem;

#[test]
fn testCreate() {
    let key = "abc";
    let value = Type::IntegerValue(100);
    let item = ShapeItem::new(Some(key), Some(value.clone()), true);

    assert_eq!(item.get_key(), Some(key));
    assert_eq!(item.get_value(), &value);
    assert!(item.is_optional());
}
