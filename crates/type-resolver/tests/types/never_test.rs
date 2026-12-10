//! Port of NeverTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/Types/NeverTest.php

use type_resolver::Type;

#[test]
fn testToString() {
    let ty = Type::Never;

    assert_eq!(ty.to_string(), "never");
}
