//! Port of ThisTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/Types/ThisTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testToString() {
    let ty = Type::This;

    assert_eq!(ty.to_string(), "$this");
}
