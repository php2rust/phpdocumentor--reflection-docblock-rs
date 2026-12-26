//! Port of NeverTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/Types/NeverTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testToString() {
    let ty = Type::Never;

    assert_eq!(ty.to_string(), "never");
}
