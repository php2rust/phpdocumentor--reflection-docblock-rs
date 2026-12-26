//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/SinceTest.php
//!
//! PHP mocks the description factory; here it is a real one, which makes
//! the same description from a text without inline tags.

use php2rs_phpdocumentor_reflection_docblock::doc_block::description_factory::DescriptionFactory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Since;

use crate::common::{RenderedOutput, context, description, tag_factory};

#[test]
fn testIfCorrectTagNameIsReturned() {
    let fixture = Since::new(Some("1.0"), Some(description("Description"))).unwrap();
    assert_eq!("since", fixture.get_name());
}

#[test]
fn testIfTagCanBeRenderedUsingDefaultFormatter() {
    let fixture = Since::new(Some("1.0"), Some(description("Description"))).unwrap();
    assert_eq!(
        "@since 1.0 Description",
        (&fixture as &dyn Tag).render(None)
    );
}

#[test]
fn testIfTagCanBeRenderedUsingSpecificFormatter() {
    let fixture = Since::new(Some("1.0"), Some(description("Description"))).unwrap();
    assert_eq!(
        "Rendered output",
        (&fixture as &dyn Tag).render(Some(&RenderedOutput))
    );
}

#[test]
fn testHasVersionNumber() {
    let expected = "1.0";
    let fixture = Since::new(Some(expected), None).unwrap();
    assert_eq!(Some(expected), fixture.get_version());
}

#[test]
fn testHasDescription() {
    let expected = description("Description");
    let fixture = Since::new(Some("1.0"), Some(expected.clone())).unwrap();
    assert_eq!(Some(&expected), fixture.get_description());
}

#[test]
fn testStringRepresentationIsReturned() {
    let fixture = Since::new(Some("1.0"), Some(description("Description"))).unwrap();
    assert_eq!("1.0 Description", fixture.to_string());
}

#[test]
fn testStringRepresentationIsReturnedWithoutDescription() {
    let fixture = Since::new(Some("1.0"), None).unwrap();
    assert_eq!("1.0", fixture.to_string());
    // ---
    let fixture = Since::new(Some("1.0"), Some(description(""))).unwrap();
    assert_eq!("1.0", fixture.to_string());
}

#[test]
fn testFactoryMethod() {
    let tags = tag_factory();
    let description_factory = DescriptionFactory::new(&tags);
    let context = context();
    let fixture = Since::create(
        Some("1.0 My Description"),
        Some(&description_factory),
        Some(&context),
    )
    .unwrap()
    .unwrap();
    assert_eq!("1.0 My Description", fixture.to_string());
    assert_eq!(Some("1.0"), fixture.get_version());
    assert_eq!(
        Some(&description("My Description")),
        fixture.get_description()
    );
}

#[test]
fn testFactoryMethodCreatesEmptySinceTag() {
    let tags = tag_factory();
    let description_factory = DescriptionFactory::new(&tags);
    let fixture = Since::create(Some(""), Some(&description_factory), Some(&context()))
        .unwrap()
        .unwrap();
    assert_eq!("", fixture.to_string());
    assert_eq!(None, fixture.get_version());
    assert_eq!(None, fixture.get_description());
}

#[test]
fn testFactoryMethodReturnsNullIfBodyDoesNotMatchRegex() {
    assert_eq!(None, Since::create(Some("dkhf<"), None, None).unwrap());
}
