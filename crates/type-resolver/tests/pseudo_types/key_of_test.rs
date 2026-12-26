//! Port of KeyOfTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/KeyOfTest.php

use php2rs_phpdocumentor_type_resolver::Type;

use crate::common::object;

fn child_type() -> Type {
    Type::ConstExpression {
        owner: Box::new(object("\\phpDocumentor\\Type")),
        expression: "ARRAY_CONST".to_owned(),
    }
}

#[test]
fn testCreate() {
    let ty = Type::KeyOf(Box::new(child_type()));

    let Type::KeyOf(actual) = &ty else {
        unreachable!()
    };
    assert_eq!(actual.as_ref(), &child_type());
    assert_eq!(ty.underlying_type(), Some(Type::ArrayKey));
}

#[test]
fn testToString() {
    let ty = Type::KeyOf(Box::new(child_type()));

    assert_eq!(ty.to_string(), "key-of<\\phpDocumentor\\Type::ARRAY_CONST>");
}
