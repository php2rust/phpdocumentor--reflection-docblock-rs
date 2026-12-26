//! Port of NoReturnTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/NoReturnTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testCreate() {
    let ty = Type::NoReturn;

    assert_eq!(ty.underlying_type(), Some(Type::Never));
}

#[test]
fn testToString() {
    assert_eq!(Type::NoReturn.to_string(), "no-return");
}
