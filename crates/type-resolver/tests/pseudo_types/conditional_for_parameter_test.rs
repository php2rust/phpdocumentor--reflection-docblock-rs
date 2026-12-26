//! Port of ConditionalForParameterTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/ConditionalForParameterTest.php

use php2rs_phpdocumentor_type_resolver::Type;
use php2rs_phpdocumentor_type_resolver::types::ConditionalForParameter;
use rstest::rstest;

fn conditional(negated: bool, parameter_name: &str) -> Type {
    Type::ConditionalForParameter(ConditionalForParameter {
        negated,
        parameter_name: parameter_name.to_owned(),
        target_type: Box::new(Type::Integer),
        if_type: Box::new(Type::Static(Vec::new())),
        else_type: Box::new(Type::array(Some(Type::Static(Vec::new())), None)),
    })
}

#[test]
fn testCreate() {
    let ty = conditional(false, "some");

    let Type::ConditionalForParameter(conditional) = &ty else {
        unreachable!()
    };
    assert!(!conditional.negated);
    assert_eq!(conditional.parameter_name, "some");
    assert_eq!(*conditional.target_type, Type::Integer);
    assert_eq!(*conditional.if_type, Type::Static(Vec::new()));
    assert_eq!(
        *conditional.else_type,
        Type::array(Some(Type::Static(Vec::new())), None)
    );
    assert_eq!(ty.underlying_type(), Some(Type::Mixed));
}

#[rstest]
#[case::basic("($test is int ? static : static[])", conditional(false, "test"))]
#[case::negated("($test2 is not int ? static : static[])", conditional(true, "test2"))]
fn testToString(#[case] expected_result: &str, #[case] ty: Type) {
    assert_eq!(ty.to_string(), expected_result);
}
