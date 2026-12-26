//! Port of ParentTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/Types/ParentTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testToString() {
    let ty = Type::Parent;

    assert_eq!(ty.to_string(), "parent");
}
