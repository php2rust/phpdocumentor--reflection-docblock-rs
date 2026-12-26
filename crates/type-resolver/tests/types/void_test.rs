//! Port of VoidTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/Types/VoidTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testToString() {
    let ty = Type::Void;

    assert_eq!(ty.to_string(), "void");
}
