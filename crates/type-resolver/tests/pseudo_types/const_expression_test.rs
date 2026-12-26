//! Port of ConstExpressionTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/ConstExpressionTest.php

use php2rs_phpdocumentor_type_resolver::Type;

use crate::common::object;

#[test]
fn testCreate() {
    let owner = object("\\Foo\\Bar");
    let ty = Type::ConstExpression {
        owner: Box::new(owner.clone()),
        expression: "*".to_owned(),
    };

    let Type::ConstExpression {
        owner: actual,
        expression,
    } = &ty
    else {
        unreachable!()
    };
    assert_eq!(actual.as_ref(), &owner);
    assert_eq!(expression, "*");
    assert_eq!(ty.underlying_type(), Some(Type::Mixed));
}
