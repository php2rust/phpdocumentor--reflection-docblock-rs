//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/SourceTest.php
//!
//! PHP's constructor takes integer-like values and checks them; here the
//! lines are `i64`, so the two tests of those checks are not ported
//! (n/a in the parity file).

use php2rs_phpdocumentor_reflection_docblock::doc_block::description_factory::DescriptionFactory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Source;
use php2rs_phpdocumentor_reflection_docblock::exception::is_invalid_argument;

use crate::common::{RenderedOutput, context, description, tag_factory};

#[test]
fn testIfCorrectTagNameIsReturned() {
    let fixture = Source::new(1, None, Some(description("Description")));
    assert_eq!("source", fixture.get_name());
}

#[test]
fn testIfTagCanBeRenderedUsingDefaultFormatter() {
    let fixture = Source::new(1, Some(10), Some(description("Description")));
    assert_eq!(
        "@source 1 10 Description",
        (&fixture as &dyn Tag).render(None)
    );
    let fixture = Source::new(1, None, Some(description("Description")));
    assert_eq!("@source 1 Description", (&fixture as &dyn Tag).render(None));
    let fixture = Source::new(1, None, None);
    assert_eq!("@source 1", (&fixture as &dyn Tag).render(None));
}

#[test]
fn testIfTagCanBeRenderedUsingSpecificFormatter() {
    let fixture = Source::new(1, None, None);
    assert_eq!(
        "Rendered output",
        (&fixture as &dyn Tag).render(Some(&RenderedOutput))
    );
}

#[test]
fn testHasStartingLine() {
    let expected = 1;
    let fixture = Source::new(expected, None, None);
    assert_eq!(expected, fixture.get_starting_line());
}

#[test]
fn testHasLineCount() {
    let expected = 2;
    let fixture = Source::new(1, Some(expected), None);
    assert_eq!(Some(expected), fixture.get_line_count());
}

#[test]
fn testHasDescription() {
    let expected = description("Description");
    let fixture = Source::new(1, None, Some(expected.clone()));
    assert_eq!(Some(&expected), fixture.get_description());
}

#[test]
fn testStringRepresentationIsReturned() {
    let fixture = Source::new(1, Some(10), Some(description("Description")));
    assert_eq!("1 10 Description", fixture.to_string());
}

#[test]
fn testStringRepresentationIsReturnedWithoutDescription() {
    let fixture = Source::new(1, None, None);
    assert_eq!("1", fixture.to_string());
    // ---
    let fixture = Source::new(1, Some(0), None);
    assert_eq!("1 0", fixture.to_string());
    // ---
    let fixture = Source::new(1, Some(10), Some(description("")));
    assert_eq!("1 10", fixture.to_string());
}

#[test]
fn testFactoryMethod() {
    let tags = tag_factory();
    let description_factory = DescriptionFactory::new(&tags);
    let context = context();
    let fixture = Source::create(
        "1 10 My Description",
        Some(&description_factory),
        Some(&context),
    )
    .unwrap();
    assert_eq!("1 10 My Description", fixture.to_string());
    assert_eq!(1, fixture.get_starting_line());
    assert_eq!(Some(10), fixture.get_line_count());
    assert_eq!(
        Some(&description("My Description")),
        fixture.get_description()
    );
}

#[test]
fn testFactoryMethodFailsIfEmptyBodyIsGiven() {
    let tags = tag_factory();
    let description_factory = DescriptionFactory::new(&tags);
    let error = Source::create("", Some(&description_factory), None).unwrap_err();
    assert!(is_invalid_argument(&error));
}

#[test]
fn testFactoryMethodFailsIfDescriptionFactoryIsNull() {
    let error = Source::create("1", None, None).unwrap_err();
    assert!(is_invalid_argument(&error));
}
