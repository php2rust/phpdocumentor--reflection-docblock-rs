//! Port of IntMaskOfTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/IntMaskOfTest.php

use php2rs_phpdocumentor_type_resolver::Type;

fn child_type() -> Type {
    Type::compound(vec![
        Type::IntegerValue(1),
        Type::IntegerValue(5),
        Type::IntegerValue(10),
    ])
}

#[test]
fn testCreate() {
    let ty = Type::IntMaskOf(Box::new(child_type()));

    let Type::IntMaskOf(actual) = &ty else {
        unreachable!()
    };
    assert_eq!(actual.as_ref(), &child_type());
    assert_eq!(ty.underlying_type(), Some(Type::Integer));
}

#[test]
fn testToString() {
    let ty = Type::IntMaskOf(Box::new(child_type()));

    assert_eq!(ty.to_string(), "int-mask-of<1|5|10>");
}
