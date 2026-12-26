//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/Factory/MethodFactoryTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::factory::MethodFactory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::{Method, MethodParameter};
use php2rs_phpdocumentor_type_resolver::Type;
use rstest::rstest;

use super::{give_type_resolver, supports_and_create};
use crate::common::{boxed, description};

#[expect(
    clippy::unwrap_used,
    reason = "a test helper; it panics as a test does"
)]
fn method(
    name: &str,
    parameters: Vec<MethodParameter>,
    return_type: Type,
    is_static: bool,
) -> Method {
    Method::new(
        name,
        parameters,
        Some(return_type),
        is_static,
        Some(description("")),
        false,
    )
    .unwrap()
}

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "MethodParameter's own flags"
)]
fn parameter(name: &str, r#type: Type, is_reference: bool, is_variadic: bool) -> MethodParameter {
    MethodParameter::new(name, r#type, is_reference, is_variadic, None)
}

#[rstest]
#[case::static_method("@method static string myMethod()", method("myMethod", vec![], Type::String, true))]
#[case::return_type("@method string myMethod()", method("myMethod", vec![], Type::String, false))]
#[case::no_return_type("@method myMethod()", method("myMethod", vec![], Type::Void, false))]
#[case::untyped_parameter(
    "@method myMethod($a)",
    method("myMethod", vec![parameter("a", Type::Mixed, false, false)], Type::Void, false)
)]
#[case::typed_parameter(
    "@method void setInteger(integer $integer)",
    method("setInteger", vec![parameter("integer", Type::Integer, false, false)], Type::Void, false)
)]
#[case::default_value(
    "@method myMethod($a = 1)",
    method(
        "myMethod",
        vec![MethodParameter::new("a", Type::Mixed, false, false, Some(Value::from("1")))],
        Type::Void,
        false
    )
)]
#[case::typed_default_value(
    "@method myMethod(int $a = 1)",
    method(
        "myMethod",
        vec![MethodParameter::new("a", Type::Integer, false, false, Some(Value::from("1")))],
        Type::Void,
        false
    )
)]
#[case::variadic(
    "@method myMethod(int ...$a)",
    method("myMethod", vec![parameter("a", Type::Integer, false, true)], Type::Void, false)
)]
#[case::reference(
    "@method myMethod(int &$a, string $b)",
    method(
        "myMethod",
        vec![parameter("a", Type::Integer, true, false), parameter("b", Type::String, false, false)],
        Type::Void,
        false
    )
)]
fn testIsCreated(#[case] tag_line: &str, #[case] tag: Method) {
    let factory = MethodFactory::new(give_type_resolver());
    let (supports, created) = supports_and_create(&factory, tag_line);
    assert!(supports);
    assert_eq!(vec![boxed(tag)], vec![created]);
}
