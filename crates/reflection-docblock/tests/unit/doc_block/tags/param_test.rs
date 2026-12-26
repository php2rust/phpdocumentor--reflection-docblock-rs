//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/ParamTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::{Tag, TagWithType};
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Param;
use php2rs_phpdocumentor_type_resolver::Type;

use crate::common::{RenderedOutput, description};

#[test]
fn testIfCorrectTagNameIsReturned() {
    let fixture = Param::new(
        Some("myParameter"),
        None,
        false,
        Some(description("Description")),
        false,
    );
    assert_eq!("param", fixture.get_name());
}

#[test]
fn testIfTagCanBeRenderedUsingDefaultFormatter() {
    let fixture = Param::new(
        Some("myParameter"),
        Some(Type::String),
        true,
        Some(description("Description")),
        false,
    );
    assert_eq!(
        "@param string ...$myParameter Description",
        (&fixture as &dyn Tag).render(None)
    );
    let fixture = Param::new(
        Some("myParameter"),
        Some(Type::String),
        false,
        Some(description("Description")),
        false,
    );
    assert_eq!(
        "@param string $myParameter Description",
        (&fixture as &dyn Tag).render(None)
    );
    let fixture = Param::new(
        Some("myParameter"),
        None,
        false,
        Some(description("Description")),
        false,
    );
    assert_eq!(
        "@param $myParameter Description",
        (&fixture as &dyn Tag).render(None)
    );
    let fixture = Param::new(Some("myParameter"), None, false, None, false);
    assert_eq!("@param $myParameter", (&fixture as &dyn Tag).render(None));
}

#[test]
fn testIfTagCanBeRenderedUsingSpecificFormatter() {
    let fixture = Param::new(Some("myParameter"), None, false, None, false);
    assert_eq!(
        "Rendered output",
        (&fixture as &dyn Tag).render(Some(&RenderedOutput))
    );
}

#[test]
fn testHasVariableName() {
    let expected = "myParameter";
    let fixture = Param::new(Some(expected), None, false, None, false);
    assert_eq!(Some(expected), fixture.get_variable_name());
}

#[test]
fn testHasType() {
    let fixture = Param::new(Some("myParameter"), Some(Type::String), false, None, false);
    assert_eq!(Some(&Type::String), fixture.get_type());
}

#[test]
fn testIfParameterIsVariadic() {
    let fixture = Param::new(Some("myParameter"), Some(Type::String), false, None, false);
    assert!(!fixture.is_variadic());
    let fixture = Param::new(Some("myParameter"), Some(Type::String), true, None, false);
    assert!(fixture.is_variadic());
}

#[test]
fn testHasDescription() {
    let expected = description("Description");
    let fixture = Param::new(Some("1.0"), None, false, Some(expected.clone()), false);
    assert_eq!(Some(&expected), fixture.get_description());
}

#[test]
fn testStringRepresentationIsReturned() {
    let fixture = Param::new(
        Some("myParameter"),
        Some(Type::String),
        true,
        Some(description("Description")),
        false,
    );
    assert_eq!("string ...$myParameter Description", fixture.to_string());
}

#[test]
fn testIsReference() {
    let fixture = Param::new(
        Some("1.0"),
        None,
        false,
        Some(description("Description")),
        false,
    );
    assert!(!fixture.is_reference());
}
