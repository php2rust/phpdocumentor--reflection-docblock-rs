//! Port of ConditionalTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/ConditionalTest.php

use php2rs_phpdocumentor_type_resolver::Type;
use php2rs_phpdocumentor_type_resolver::types::Conditional;
use rstest::rstest;

use crate::common::object;

fn conditional(negated: bool) -> Type {
    Type::Conditional(Conditional {
        negated,
        subject_type: Box::new(object("\\phpDocumentor\\T")),
        target_type: Box::new(Type::Integer),
        if_type: Box::new(Type::Static(Vec::new())),
        else_type: Box::new(Type::array(Some(Type::Static(Vec::new())), None)),
    })
}

#[test]
fn testCreate() {
    let ty = conditional(false);

    let Type::Conditional(conditional) = &ty else {
        unreachable!()
    };
    assert!(!conditional.negated);
    assert_eq!(*conditional.subject_type, object("\\phpDocumentor\\T"));
    assert_eq!(*conditional.target_type, Type::Integer);
    assert_eq!(*conditional.if_type, Type::Static(Vec::new()));
    assert_eq!(
        *conditional.else_type,
        Type::array(Some(Type::Static(Vec::new())), None)
    );
    assert_eq!(ty.underlying_type(), Some(Type::Mixed));
}

#[rstest]
#[case::basic("(\\phpDocumentor\\T is int ? static : static[])", conditional(false))]
#[case::negated(
    "(\\phpDocumentor\\T is not int ? static : static[])",
    conditional(true)
)]
fn testToString(#[case] expected_result: &str, #[case] ty: Type) {
    assert_eq!(ty.to_string(), expected_result);
}
