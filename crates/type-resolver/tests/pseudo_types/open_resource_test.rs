//! Port of OpenResourceTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/OpenResourceTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testCreate() {
    let ty = Type::OpenResource;

    assert_eq!(ty.underlying_type(), Some(Type::Resource));
}

#[test]
fn testToString() {
    assert_eq!(Type::OpenResource.to_string(), "open-resource");
}
