//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/GenericTest.php
//!
//! PHP mocks the description factory; here it is a real one.

use php2rs_phpdocumentor_reflection_docblock::doc_block::description_factory::DescriptionFactory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Generic;
use php2rs_phpdocumentor_reflection_docblock::exception::is_invalid_argument;

use crate::common::{RenderedOutput, context, description, tag_factory};

#[test]
fn testIfCorrectTagNameIsReturned() {
    let fixture = Generic::new("generic", Some(description("Description"))).unwrap();
    assert_eq!("generic", fixture.get_name());
}

#[test]
fn testIfTagCanBeRenderedUsingDefaultFormatter() {
    let fixture = Generic::new("generic", Some(description("Description"))).unwrap();
    assert_eq!("@generic Description", (&fixture as &dyn Tag).render(None));
}

#[test]
fn testIfTagCanBeRenderedUsingSpecificFormatter() {
    let fixture = Generic::new("generic", Some(description("Description"))).unwrap();
    assert_eq!(
        "Rendered output",
        (&fixture as &dyn Tag).render(Some(&RenderedOutput))
    );
}

#[test]
fn testHasDescription() {
    let expected = description("Description");
    let fixture = Generic::new("generic", Some(expected.clone())).unwrap();
    assert_eq!(Some(&expected), fixture.get_description());
}

#[test]
fn testStringRepresentationIsReturned() {
    let fixture = Generic::new("generic", Some(description("Description"))).unwrap();
    assert_eq!("Description", fixture.to_string());
}

#[test]
fn testStringRepresentationIsReturnedWithoutDescription() {
    let fixture = Generic::new("generic", None).unwrap();
    assert_eq!("", fixture.to_string());
    // ---
    let fixture = Generic::new("generic", Some(description(""))).unwrap();
    assert_eq!("", fixture.to_string());
}

#[test]
fn testFactoryMethod() {
    let tags = tag_factory();
    let description_factory = DescriptionFactory::new(&tags);
    let context = context();
    let fixture = Generic::create(
        "My Description",
        "generic",
        Some(&description_factory),
        Some(&context),
    )
    .unwrap();
    assert_eq!("My Description", fixture.to_string());
    assert_eq!("generic", fixture.get_name());
    assert_eq!(
        Some(&description("My Description")),
        fixture.get_description()
    );
}

#[test]
fn testFactoryMethodFailsIfNameIsNotEmpty() {
    let error = Generic::create("", "", None, None).unwrap_err();
    assert!(is_invalid_argument(&error));
}

#[test]
fn testFactoryMethodFailsIfNameContainsIllegalCharacters() {
    let error = Generic::create("", "name/myname", None, None).unwrap_err();
    assert!(is_invalid_argument(&error));
}
