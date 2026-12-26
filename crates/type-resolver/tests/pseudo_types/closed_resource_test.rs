//! Port of ClosedResourceTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/ClosedResourceTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testCreate() {
    let ty = Type::ClosedResource;

    assert_eq!(ty.underlying_type(), Some(Type::Resource));
}

#[test]
fn testToString() {
    assert_eq!(Type::ClosedResource.to_string(), "closed-resource");
}
