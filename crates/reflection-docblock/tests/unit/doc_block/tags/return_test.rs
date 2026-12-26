//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/ReturnTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::{Tag, TagWithType};
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Return_;
use php2rs_phpdocumentor_type_resolver::Type;

use crate::common::{RenderedOutput, description};

#[test]
fn testIfCorrectTagNameIsReturned() {
    let fixture = Return_::new(Type::String, Some(description("Description")));
    assert_eq!("return", fixture.get_name());
}

#[test]
fn testIfTagCanBeRenderedUsingDefaultFormatter() {
    let fixture = Return_::new(Type::String, Some(description("Description")));
    assert_eq!(
        "@return string Description",
        (&fixture as &dyn Tag).render(None)
    );
}

#[test]
fn testIfTagCanBeRenderedUsingSpecificFormatter() {
    let fixture = Return_::new(Type::String, Some(description("Description")));
    assert_eq!(
        "Rendered output",
        (&fixture as &dyn Tag).render(Some(&RenderedOutput))
    );
}

#[test]
fn testHasType() {
    let fixture = Return_::new(Type::String, None);
    assert_eq!(Some(&Type::String), fixture.get_type());
}

#[test]
fn testHasDescription() {
    let expected = description("Description");
    let fixture = Return_::new(Type::String, Some(expected.clone()));
    assert_eq!(Some(&expected), fixture.get_description());
}

#[test]
fn testStringRepresentationIsReturned() {
    let fixture = Return_::new(Type::String, Some(description("Description")));
    assert_eq!("string Description", fixture.to_string());
}

#[test]
fn testStringRepresentationIsReturnedWithoutDescription() {
    let fixture = Return_::new(Type::String, None);
    assert_eq!("string", fixture.to_string());
    // ---
    let fixture = Return_::new(Type::String, Some(description("")));
    assert_eq!("string", fixture.to_string());
}
