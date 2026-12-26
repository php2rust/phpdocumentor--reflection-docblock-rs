//! Port of ResourceTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/Types/ResourceTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testToString() {
    let ty = Type::Resource;

    assert_eq!(ty.to_string(), "resource");
}
