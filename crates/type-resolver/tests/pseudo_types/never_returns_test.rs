//! Port of NeverReturnsTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/NeverReturnsTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testCreate() {
    let ty = Type::NeverReturns;

    assert_eq!(ty.underlying_type(), Some(Type::Never));
}

#[test]
fn testToString() {
    assert_eq!(Type::NeverReturns.to_string(), "never-returns");
}
