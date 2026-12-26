//! Port of PublicPropertiesOfTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/PublicPropertiesOfTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testToString() {
    let ty = Type::PublicPropertiesOf(Box::new(Type::SelfType(Vec::new())));

    assert_eq!(ty.to_string(), "public-properties-of<self>");
}
