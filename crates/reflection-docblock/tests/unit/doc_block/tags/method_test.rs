//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/MethodTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::{Method, MethodParameter};
use php2rs_phpdocumentor_reflection_docblock::exception::CANNOT_CREATE_TAG;
use php2rs_phpdocumentor_type_resolver::Type;

use crate::common::{RenderedOutput, description};

#[expect(
    clippy::unwrap_used,
    reason = "a test helper; it panics as a test does"
)]
fn method(name: &str) -> Method {
    Method::new(name, Vec::new(), None, false, None, false).unwrap()
}

fn arguments() -> Vec<MethodParameter> {
    vec![
        MethodParameter::new("argument1", Type::String, false, false, None),
        MethodParameter::new("argument2", Type::Object(None), false, false, None),
    ]
}

#[test]
fn testIfCorrectTagNameIsReturned() {
    let fixture = method("myMethod");
    assert_eq!("method", fixture.get_name());
}

#[test]
fn testIfTagCanBeRenderedUsingDefaultFormatter() {
    let fixture = Method::new(
        "myMethod",
        arguments(),
        Some(Type::Void),
        true,
        Some(description("My Description")),
        false,
    )
    .unwrap();
    assert_eq!(
        "@method static void myMethod(string $argument1, object $argument2) My Description",
        (&fixture as &dyn Tag).render(None)
    );
}

#[test]
fn testIfTagCanBeRenderedUsingSpecificFormatter() {
    let fixture = method("myMethod");
    assert_eq!(
        "Rendered output",
        (&fixture as &dyn Tag).render(Some(&RenderedOutput))
    );
}

#[test]
fn testHasMethodName() {
    let expected = "myMethod";
    let fixture = method(expected);
    assert_eq!(expected, fixture.get_method_name());
}

#[test]
fn testHasArguments() {
    let arguments = vec![MethodParameter::new(
        "argument1",
        Type::String,
        false,
        false,
        None,
    )];
    let fixture = Method::new("myMethod", arguments.clone(), None, false, None, false).unwrap();
    assert_eq!(arguments.as_slice(), fixture.get_parameters());
}

#[test]
fn testHasReturnType() {
    let fixture = Method::new(
        "myMethod",
        Vec::new(),
        Some(Type::String),
        false,
        None,
        false,
    )
    .unwrap();
    assert_eq!(&Type::String, fixture.get_return_type());
}

#[test]
fn testReturnTypeCanBeInferredAsVoid() {
    let fixture = method("myMethod");
    assert_eq!(&Type::Void, fixture.get_return_type());
}

#[test]
fn testMethodCanBeStatic() {
    let fixture = Method::new("myMethod", Vec::new(), None, false, None, false).unwrap();
    assert!(!fixture.is_static());
    let fixture = Method::new("myMethod", Vec::new(), None, true, None, false).unwrap();
    assert!(fixture.is_static());
}

#[test]
fn testHasDescription() {
    let expected = description("Description");
    let fixture = Method::new(
        "myMethod",
        Vec::new(),
        None,
        false,
        Some(expected.clone()),
        false,
    )
    .unwrap();
    assert_eq!(Some(&expected), fixture.get_description());
}

#[test]
fn testStringRepresentationIsReturned() {
    let fixture = Method::new(
        "myMethod",
        arguments(),
        Some(Type::Void),
        true,
        Some(description("My Description")),
        false,
    )
    .unwrap();
    assert_eq!(
        "static void myMethod(string $argument1, object $argument2) My Description",
        fixture.to_string()
    );
}

#[test]
fn testStringRepresentationIsReturnedWithoutDescription() {
    let fixture = Method::new(
        "myMethod",
        Vec::new(),
        None,
        false,
        Some(description("")),
        false,
    )
    .unwrap();
    assert_eq!("void myMethod()", fixture.to_string());
    let fixture =
        Method::new("myMethod", arguments(), Some(Type::Void), true, None, false).unwrap();
    assert_eq!(
        "static void myMethod(string $argument1, object $argument2)",
        fixture.to_string()
    );
}

#[test]
fn testReturnsReference() {
    let fixture = Method::new(
        "myMethod",
        Vec::new(),
        Some(Type::String),
        false,
        None,
        false,
    )
    .unwrap();
    assert!(!fixture.returns_reference());
}

#[test]
fn testFactoryMethodThrows() {
    let error = Method::create("").unwrap_err();
    assert_eq!(CANNOT_CREATE_TAG, error.class);
}
