//! Port of CallableTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/Types/CallableTest.php

use php2rs_phpdocumentor_type_resolver::Type;
use php2rs_phpdocumentor_type_resolver::types::{Callable, CallableParameter, ParameterFlags};
use rstest::rstest;

use crate::common::object;

const ALL: ParameterFlags = ParameterFlags {
    is_reference: true,
    is_variadic: true,
    is_optional: true,
};

fn parameter(ty: Type, name: Option<&str>, flags: ParameterFlags) -> CallableParameter {
    CallableParameter::new(ty, name, flags)
}

#[test]
fn testCreate() {
    let identifier = "callable";
    let parameters = vec![
        parameter(object("\\phpDocumentor\\A"), Some("a"), ALL),
        parameter(object("\\phpDocumentor\\B"), None, ALL),
        parameter(
            object("\\phpDocumentor\\C"),
            None,
            ParameterFlags::default(),
        ),
    ];
    let return_type = object("\\phpDocumentor\\Foo");
    let ty = Callable::new(identifier, parameters.clone(), Some(return_type.clone()));

    assert_eq!(ty.get_identifier(), identifier);
    assert_eq!(ty.get_parameters(), parameters.as_slice());
    assert_eq!(ty.get_return_type(), Some(&return_type));
}

#[rstest]
#[case::basic("callable", Type::Callable(Callable::default()))]
#[case::pure(
    "pure-callable(int): int",
    Type::Callable(Callable::new(
        "pure-callable",
        vec![parameter(Type::Integer, None, ParameterFlags::default())],
        Some(Type::Integer),
    ))
)]
#[case::closure(
    "\\Closure",
    Type::Callable(Callable::new("\\Closure", Vec::new(), None))
)]
#[case::with_different_types(
    "callable(\\phpDocumentor\\C, \\phpDocumentor\\A &...$a=, \\phpDocumentor\\B &...=): \\phpDocumentor\\Foo",
    Type::Callable(Callable::new(
        "callable",
        vec![
            parameter(object("\\phpDocumentor\\C"), None, ParameterFlags::default()),
            parameter(object("\\phpDocumentor\\A"), Some("a"), ALL),
            parameter(object("\\phpDocumentor\\B"), None, ALL),
        ],
        Some(object("\\phpDocumentor\\Foo")),
    ))
)]
#[case::return_callable(
    "Closure(mixed): (callable(mixed): mixed)",
    Type::Callable(Callable::new(
        "Closure",
        vec![parameter(Type::Mixed, None, ParameterFlags::default())],
        Some(Type::Callable(Callable::new(
            "callable",
            vec![parameter(Type::Mixed, None, ParameterFlags::default())],
            Some(Type::Mixed),
        ))),
    ))
)]
fn testToString(#[case] expected_result: &str, #[case] ty: Type) {
    assert_eq!(ty.to_string(), expected_result);
}
