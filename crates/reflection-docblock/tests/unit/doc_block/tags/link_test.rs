//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/LinkTest.php
//!
//! PHP mocks the description factory; here it is a real one.

use php2rs_phpdocumentor_reflection_docblock::doc_block::description_factory::DescriptionFactory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Link;

use crate::common::{RenderedOutput, context, description, tag_factory};

#[test]
fn testIfCorrectTagNameIsReturned() {
    let fixture = Link::new("http://this.is.my/link", Some(description("Description")));
    assert_eq!("link", fixture.get_name());
}

#[test]
fn testIfTagCanBeRenderedUsingDefaultFormatter() {
    let fixture = Link::new("http://this.is.my/link", Some(description("Description")));
    assert_eq!(
        "@link http://this.is.my/link Description",
        (&fixture as &dyn Tag).render(None)
    );
}

#[test]
fn testIfTagCanBeRenderedUsingSpecificFormatter() {
    let fixture = Link::new("http://this.is.my/link", Some(description("Description")));
    assert_eq!(
        "Rendered output",
        (&fixture as &dyn Tag).render(Some(&RenderedOutput))
    );
}

#[test]
fn testHasLinkUrl() {
    let expected = "http://this.is.my/link";
    let fixture = Link::new(expected, None);
    assert_eq!(expected, fixture.get_link());
}

#[test]
fn testHasDescription() {
    let expected = description("Description");
    let fixture = Link::new("http://this.is.my/link", Some(expected.clone()));
    assert_eq!(Some(&expected), fixture.get_description());
}

#[test]
fn testStringRepresentationIsReturned() {
    let fixture = Link::new("http://this.is.my/link", Some(description("Description")));
    assert_eq!("http://this.is.my/link Description", fixture.to_string());
}

#[test]
fn testStringRepresentationIsReturnedWithoutDescription() {
    let fixture = Link::new("http://this.is.my/link", None);
    assert_eq!("http://this.is.my/link", fixture.to_string());
    // ---
    let fixture = Link::new("http://this.is.my/link", Some(description("")));
    assert_eq!("http://this.is.my/link", fixture.to_string());
}

#[test]
fn testFactoryMethod() {
    let tags = tag_factory();
    let description_factory = DescriptionFactory::new(&tags);
    let context = context();
    let fixture = Link::create(
        "http://this.is.my/link My Description",
        Some(&description_factory),
        Some(&context),
    )
    .unwrap();
    assert_eq!("http://this.is.my/link My Description", fixture.to_string());
    assert_eq!("http://this.is.my/link", fixture.get_link());
    assert_eq!(
        Some(&description("My Description")),
        fixture.get_description()
    );
}

#[test]
fn testFactoryMethodWithoutSpaceBeforeUrl() {
    let tags = tag_factory();
    let description_factory = DescriptionFactory::new(&tags);
    let fixture = Link::create(
        "http://this.is.my/link My Description ",
        Some(&description_factory),
        Some(&context()),
    )
    .unwrap();
    assert_eq!(
        "http://this.is.my/link My Description ",
        fixture.to_string()
    );
    assert_eq!(
        "My Description ",
        fixture.get_description().unwrap().to_string()
    );
}

#[test]
fn testFactoryMethodWithSpaceBeforeUrl() {
    let tags = tag_factory();
    let description_factory = DescriptionFactory::new(&tags);
    let fixture = Link::create(
        " http://this.is.my/link My Description ",
        Some(&description_factory),
        Some(&context()),
    )
    .unwrap();
    assert_eq!(
        "http://this.is.my/link My Description ",
        fixture.to_string()
    );
    assert_eq!(
        "http://this.is.my/link My Description ",
        fixture.get_description().unwrap().to_string()
    );
}

#[test]
fn testFactoryMethodCreatesEmptyLinkTag() {
    let tags = tag_factory();
    let description_factory = DescriptionFactory::new(&tags);
    let fixture = Link::create("", Some(&description_factory), Some(&context())).unwrap();
    assert_eq!("", fixture.to_string());
    assert_eq!("", fixture.get_link());
    assert_eq!(None, fixture.get_description());
}
