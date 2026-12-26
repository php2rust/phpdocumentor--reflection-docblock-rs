//! Port of PropertiesOfTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/PropertiesOfTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testCreate() {
    let child_type = Type::SelfType(Vec::new());
    let ty = Type::PropertiesOf(Box::new(child_type.clone()));

    let Type::PropertiesOf(actual) = &ty else {
        unreachable!()
    };
    assert_eq!(actual.as_ref(), &child_type);
    assert_eq!(
        ty.underlying_type(),
        Some(Type::array(Some(Type::Mixed), Some(Type::String)))
    );
    assert_eq!(ty.get_key_type(), Some(Type::String));
    assert_eq!(ty.get_value_type(), Some(Type::Mixed));
}

#[test]
fn testToString() {
    let ty = Type::PropertiesOf(Box::new(Type::SelfType(Vec::new())));

    assert_eq!(ty.to_string(), "properties-of<self>");
}
