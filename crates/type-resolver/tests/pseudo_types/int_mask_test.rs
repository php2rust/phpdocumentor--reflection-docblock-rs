//! Port of IntMaskTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/IntMaskTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testCreate() {
    let child_types = vec![
        Type::IntegerValue(1),
        Type::IntegerValue(5),
        Type::IntegerValue(10),
    ];
    let ty = Type::IntMask(child_types.clone());

    let Type::IntMask(actual) = &ty else {
        unreachable!()
    };
    assert_eq!(actual, &child_types);
    assert_eq!(ty.underlying_type(), Some(Type::Integer));
}

#[test]
fn testToString() {
    let ty = Type::IntMask(vec![
        Type::IntegerValue(1),
        Type::IntegerValue(510),
        Type::IntegerValue(6000),
    ]);

    assert_eq!(ty.to_string(), "int-mask<1, 510, 6000>");
}
