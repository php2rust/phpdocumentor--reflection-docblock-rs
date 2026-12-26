//! Port of NumericResolverTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/NumericResolverTest.php

use php2rs_phpdocumentor_type_resolver::types::aggregated_contains;
use php2rs_phpdocumentor_type_resolver::{Context, Type, TypeResolver};

#[test]
fn testResolvingIntRange() {
    let fixture = TypeResolver::default();
    let resolved_type = fixture
        .resolve("numeric", Some(&Context::new("", Vec::new())))
        .unwrap();

    assert!(resolved_type.instance_of("Numeric_"));
    assert_eq!(resolved_type.to_string(), "numeric");
    let underlying_type = resolved_type.underlying_type().unwrap();
    assert!(underlying_type.instance_of("Compound"));
    let parts = underlying_type.aggregated_types().unwrap();
    assert!(!aggregated_contains(&parts, &Type::String));
    assert!(aggregated_contains(&parts, &Type::NumericString));
}
