//! Port of ProtectedPropertiesOfTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/ProtectedPropertiesOfTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testToString() {
    let ty = Type::ProtectedPropertiesOf(Box::new(Type::SelfType(Vec::new())));

    assert_eq!(ty.to_string(), "protected-properties-of<self>");
}
