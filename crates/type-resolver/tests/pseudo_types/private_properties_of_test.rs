//! Port of PrivatePropertiesOfTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/PrivatePropertiesOfTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testToString() {
    let ty = Type::PrivatePropertiesOf(Box::new(Type::SelfType(Vec::new())));

    assert_eq!(ty.to_string(), "private-properties-of<self>");
}
