//! Port of FalseTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/FalseTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testExposesUnderlyingType() {
    let r#false = Type::False;

    assert!(r#false.underlying_type().unwrap().instance_of("Boolean"));
}

#[test]
fn testFalseStringifyCorrectly() {
    let r#false = Type::False;

    assert_eq!(r#false.to_string(), "false");
}
