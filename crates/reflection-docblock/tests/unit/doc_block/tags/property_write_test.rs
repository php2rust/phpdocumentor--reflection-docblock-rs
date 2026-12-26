//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/PropertyWriteTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::{Tag, TagWithType};
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::PropertyWrite;
use php2rs_phpdocumentor_type_resolver::Type;

use crate::common::{RenderedOutput, description};

#[test]
fn testIfCorrectTagNameIsReturned() {
    let fixture = PropertyWrite::new("myProperty", None, Some(description("Description")));
    assert_eq!("property-write", fixture.get_name());
}

#[test]
fn testIfTagCanBeRenderedUsingDefaultFormatter() {
    let fixture = PropertyWrite::new(
        "myProperty",
        Some(Type::String),
        Some(description("Description")),
    );
    assert_eq!(
        "@property-write string $myProperty Description",
        (&fixture as &dyn Tag).render(None)
    );
    let fixture = PropertyWrite::new("myProperty", None, Some(description("Description")));
    assert_eq!(
        "@property-write $myProperty Description",
        (&fixture as &dyn Tag).render(None)
    );
    let fixture = PropertyWrite::new("myProperty", None, None);
    assert_eq!(
        "@property-write $myProperty",
        (&fixture as &dyn Tag).render(None)
    );
}

#[test]
fn testIfTagCanBeRenderedUsingSpecificFormatter() {
    let fixture = PropertyWrite::new("myProperty", None, None);
    assert_eq!(
        "Rendered output",
        (&fixture as &dyn Tag).render(Some(&RenderedOutput))
    );
}

#[test]
fn testHasVariableName() {
    let expected = "myProperty";
    let fixture = PropertyWrite::new(expected, None, None);
    assert_eq!(expected, fixture.get_variable_name());
}

#[test]
fn testHasType() {
    let fixture = PropertyWrite::new("myProperty", Some(Type::String), None);
    assert_eq!(Some(&Type::String), fixture.get_type());
}

#[test]
fn testHasDescription() {
    let expected = description("Description");
    let fixture = PropertyWrite::new("1.0", None, Some(expected.clone()));
    assert_eq!(Some(&expected), fixture.get_description());
}

#[test]
fn testStringRepresentationIsReturned() {
    let fixture = PropertyWrite::new(
        "myProperty",
        Some(Type::String),
        Some(description("Description")),
    );
    assert_eq!("string $myProperty Description", fixture.to_string());
}
