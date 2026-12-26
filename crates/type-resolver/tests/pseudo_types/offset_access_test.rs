//! Port of OffsetAccessTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/OffsetAccessTest.php

use php2rs_phpdocumentor_type_resolver::Type;
use rstest::rstest;

use crate::common::object;

fn offset_access(ty: Type, offset: Type) -> Type {
    Type::OffsetAccess {
        ty: Box::new(ty),
        offset: Box::new(offset),
    }
}

#[test]
fn testCreate() {
    let main_type = object("\\phpDocumentor\\MyArray");
    let offset = Type::StringValue("bar".to_owned());
    let ty = offset_access(main_type.clone(), offset.clone());

    let Type::OffsetAccess {
        ty: actual_type,
        offset: actual_offset,
    } = &ty
    else {
        unreachable!()
    };
    assert_eq!(actual_type.as_ref(), &main_type);
    assert_eq!(actual_offset.as_ref(), &offset);
    assert_eq!(ty.underlying_type(), Some(Type::Mixed));
}

#[rstest]
#[case::basic(
    "\\phpDocumentor\\MyArray[\"bar\"]",
    offset_access(object("\\phpDocumentor\\MyArray"), Type::StringValue("bar".to_owned()))
)]
#[case::with_const_expression(
    "(\\phpDocumentor\\Foo::SOME_ARRAY)[\"bar\"]",
    offset_access(
        Type::ConstExpression {
            owner: Box::new(object("\\phpDocumentor\\Foo")),
            expression: "SOME_ARRAY".to_owned(),
        },
        Type::StringValue("bar".to_owned()),
    )
)]
fn testToString(#[case] expected_result: &str, #[case] ty: Type) {
    assert_eq!(ty.to_string(), expected_result);
}
