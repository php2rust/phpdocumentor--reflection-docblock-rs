//! Port of NeverReturnTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/NeverReturnTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testCreate() {
    let ty = Type::NeverReturn;

    assert_eq!(ty.underlying_type(), Some(Type::Never));
}

#[test]
fn testToString() {
    assert_eq!(Type::NeverReturn.to_string(), "never-return");
}
