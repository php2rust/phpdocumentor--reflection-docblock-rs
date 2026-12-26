//! Port of TrueTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/TrueTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testExposesUnderlyingType() {
    let r#true = Type::True;

    assert!(r#true.underlying_type().unwrap().instance_of("Boolean"));
}

#[test]
fn testTrueStringifyCorrectly() {
    let r#true = Type::True;

    assert_eq!(r#true.to_string(), "true");
}
