//! Port of BooleanTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/Types/BooleanTest.php

use type_resolver::Type;

#[test]
fn testToString() {
    let ty = Type::Boolean;

    assert_eq!(ty.to_string(), "bool");
}
