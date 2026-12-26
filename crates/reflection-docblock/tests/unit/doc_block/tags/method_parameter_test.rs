//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/MethodParameterTest.php

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::MethodParameter;
use php2rs_phpdocumentor_type_resolver::Type;
use rstest::rstest;

use crate::common::object;

#[expect(
    clippy::unwrap_used,
    reason = "a test helper; it panics as a test does"
)]
fn list(values: Vec<Value>) -> Value {
    let mut array = PhpArray::new();
    for value in values {
        array.push(value).unwrap();
    }
    Value::Array(array)
}

fn collection_default_values_provider(case: usize) -> (Type, Value, &'static str) {
    match case {
        0 => (Type::String, Value::from("1"), "'1'"),
        1 => (Type::Integer, Value::Int(1), "1"),
        2 => (Type::Boolean, Value::Bool(true), "true"),
        3 => (Type::Float, Value::Float(1.23), "1.23"),
        4 => (
            Type::array(None, None),
            list(vec![Value::Int(1), Value::from("2"), Value::Bool(true)]),
            "[1,'2',true]",
        ),
        5 => (
            Type::array(None, None),
            list(vec![
                list(vec![Value::Int(1), Value::Int(2)]),
                Value::from("2"),
                Value::Bool(true),
            ]),
            "[[1,2],'2',true]",
        ),
        6 => (Type::nullable(Type::Float), Value::Null, "null"),
        7 => (Type::nullable(Type::Float), Value::Float(1.23), "1.23"),
        8 => (
            object("\\stdClass"),
            StdClass::object(PhpArray::new()),
            "new stdClass()",
        ),
        _ => unreachable!(),
    }
}

#[rstest]
#[case::string(0)]
#[case::integer(1)]
#[case::boolean(2)]
#[case::float(3)]
#[case::array(4)]
#[case::nested_array(5)]
#[case::nullable_null(6)]
#[case::nullable_float(7)]
#[case::object(8)]
fn testIfTagCanBeRenderedUsingMethodParameterWithDefaultValue(#[case] case: usize) {
    let (r#type, default_value, default_value_str) = collection_default_values_provider(case);
    let fixture = MethodParameter::new(
        "argument",
        r#type.clone(),
        false,
        false,
        Some(default_value),
    );
    assert_eq!(
        (
            format!("{type} $argument = {default_value_str}"),
            Some(default_value_str.to_owned())
        ),
        (fixture.to_string(), fixture.get_default_value())
    );
}

#[test]
fn testIfTagCanBeRenderedUsingMethodParameterWithNoDefaultValue() {
    let fixture = MethodParameter::new("argument", Type::Float, false, false, None);
    assert_eq!("float $argument", fixture.to_string());
}
