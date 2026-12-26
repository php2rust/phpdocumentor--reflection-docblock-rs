//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/DeprecatedTest.php
//!
//! PHP mocks the description factory; here it is a real one, which makes
//! the same description from a text without inline tags.

use php2rs_phpdocumentor_reflection_docblock::doc_block::description_factory::DescriptionFactory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Deprecated;

use crate::common::{RenderedOutput, context, description, tag_factory};

#[test]
fn testIfCorrectTagNameIsReturned() {
    let fixture = Deprecated::new(Some("1.0"), Some(description("Description"))).unwrap();
    assert_eq!("deprecated", fixture.get_name());
}

#[test]
fn testIfTagCanBeRenderedUsingDefaultFormatter() {
    let fixture = Deprecated::new(Some("1.0"), Some(description("Description"))).unwrap();
    assert_eq!(
        "@deprecated 1.0 Description",
        (&fixture as &dyn Tag).render(None)
    );
}

#[test]
fn testIfTagCanBeRenderedUsingSpecificFormatter() {
    let fixture = Deprecated::new(Some("1.0"), Some(description("Description"))).unwrap();
    assert_eq!(
        "Rendered output",
        (&fixture as &dyn Tag).render(Some(&RenderedOutput))
    );
}

#[test]
fn testHasVersionNumber() {
    let expected = "1.0";
    let fixture = Deprecated::new(Some(expected), None).unwrap();
    assert_eq!(Some(expected), fixture.get_version());
}

#[test]
fn testHasDescription() {
    let expected = description("Description");
    let fixture = Deprecated::new(Some("1.0"), Some(expected.clone())).unwrap();
    assert_eq!(Some(&expected), fixture.get_description());
}

#[test]
fn testStringRepresentationIsReturned() {
    let fixture = Deprecated::new(Some("1.0"), Some(description("Description"))).unwrap();
    assert_eq!("1.0 Description", fixture.to_string());
    // ---
    let fixture = Deprecated::new(None, Some(description("My Description"))).unwrap();
    assert_eq!("My Description", fixture.to_string());
}

#[test]
fn testStringRepresentationIsReturnedWithoutDescription() {
    let fixture = Deprecated::new(None, Some(description(""))).unwrap();
    assert_eq!("", fixture.to_string());
    // ---
    let fixture = Deprecated::new(Some("1.0"), Some(description(""))).unwrap();
    assert_eq!("1.0", fixture.to_string());
    // ---
    let fixture = Deprecated::new(Some("1.0"), None).unwrap();
    assert_eq!("1.0", fixture.to_string());
}

#[test]
fn testFactoryMethod() {
    let tags = tag_factory();
    let description_factory = DescriptionFactory::new(&tags);
    let context = context();
    let fixture = Deprecated::create(
        Some("1.0 My Description"),
        Some(&description_factory),
        Some(&context),
    )
    .unwrap();
    assert_eq!("1.0 My Description", fixture.to_string());
    assert_eq!(Some("1.0"), fixture.get_version());
    assert_eq!(
        Some(&description("My Description")),
        fixture.get_description()
    );
}

#[test]
fn testFactoryMethodCreatesEmptyDeprecatedTag() {
    let tags = tag_factory();
    let description_factory = DescriptionFactory::new(&tags);
    let fixture =
        Deprecated::create(Some(""), Some(&description_factory), Some(&context())).unwrap();
    assert_eq!("", fixture.to_string());
    assert_eq!(None, fixture.get_version());
    assert_eq!(None, fixture.get_description());
}

#[test]
fn testFactoryMethodReturnsNullIfBodyDoesNotMatchRegex() {
    assert_eq!(
        Deprecated::default(),
        Deprecated::create(Some("dkhf<"), None, None).unwrap()
    );
}
