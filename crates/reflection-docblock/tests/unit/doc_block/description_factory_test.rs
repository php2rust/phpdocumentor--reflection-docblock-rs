//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/DescriptionFactoryTest.php
//!
//! PHP mocks the tag factory; here a test double checks the tag lines it
//! is given and answers with the tags the mock returns.

use std::cell::RefCell;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_reflection_docblock::doc_block::description::Description;
use php2rs_phpdocumentor_reflection_docblock::doc_block::description_factory::DescriptionFactory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::factory::Factory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::{InvalidTag, Link};
use php2rs_phpdocumentor_type_resolver::Context;
use rstest::rstest;

use crate::common::{context, description};

/// A tag line the double expects (`None`: any), with its answer.
type Expected = (Option<&'static str>, Box<dyn Tag>);

/// A `TagFactory` mock: the expected tag lines, each with its answer.
struct TagFactoryDouble {
    expected: RefCell<Vec<Expected>>,
}

impl TagFactoryDouble {
    fn never() -> Self {
        Self::returning(Vec::new())
    }

    fn returning(expected: Vec<(Option<&'static str>, Box<dyn Tag>)>) -> Self {
        Self {
            expected: RefCell::new(expected),
        }
    }

    fn assert_done(&self) {
        assert!(
            self.expected.borrow().is_empty(),
            "create() was called fewer times than expected"
        );
    }
}

impl Factory for TagFactoryDouble {
    fn create(&self, tag_line: &str, context: Option<&Context>) -> Result<Box<dyn Tag>, Thrown> {
        assert_eq!(Some(&self::context()), context);
        let mut expected = self.expected.borrow_mut();
        assert!(
            !expected.is_empty(),
            "create() was not expected: {tag_line}"
        );
        let (line, tag) = expected.remove(0);
        if let Some(line) = line {
            assert_eq!(line, tag_line);
        }
        Ok(tag)
    }
}

fn link(text: &str) -> Box<dyn Tag> {
    Box::new(Link::new("http://phpdoc.org/", Some(description(text))))
}

#[rstest]
#[case::plain("This is text for a description.")]
#[case::opening_brace("This is text for a description containing { that is literal.")]
#[case::closing_brace("This is text for a description containing } that is literal.")]
#[case::braces("This is text for a description with {just a text} that is not a tag.")]
fn testDescriptionCanParseASimpleString(#[case] contents: &str) {
    let tag_factory = TagFactoryDouble::never();
    let factory = DescriptionFactory::new(&tag_factory);
    let description = factory.create(contents, Some(&context())).unwrap();
    assert_eq!(contents, description.render(None).unwrap());
}

#[rstest]
#[case::at_sign(
    "This is text for a description with a {@}.",
    "This is text for a description with a @."
)]
#[case::not_an_escape(
    "This is text for a description with a {@*}.",
    "This is text for a description with a {@*}."
)]
#[case::closing_brace(
    "This is text for a description with a {}.",
    "This is text for a description with a }."
)]
fn testEscapeSequences(#[case] contents: &str, #[case] expected: &str) {
    let tag_factory = TagFactoryDouble::never();
    let factory = DescriptionFactory::new(&tag_factory);
    let description = factory.create(contents, Some(&context())).unwrap();
    assert_eq!(expected, description.render(None).unwrap());
}

#[test]
fn testDescriptionCanParseAStringWithInlineTag() {
    let contents =
        "This is text for a {@link http://phpdoc.org/ description} that uses an inline tag.";
    let tag_factory = TagFactoryDouble::returning(vec![(
        Some("@link http://phpdoc.org/ description"),
        link("description"),
    )]);
    let factory = DescriptionFactory::new(&tag_factory);
    let description = factory.create(contents, Some(&context())).unwrap();
    assert_eq!(contents, description.render(None).unwrap());
    tag_factory.assert_done();
}

#[test]
fn testDescriptionCanParseAStringStartingWithInlineTag() {
    let contents =
        "{@link http://phpdoc.org/ This} is text for a description that starts with an inline tag.";
    let tag_factory =
        TagFactoryDouble::returning(vec![(Some("@link http://phpdoc.org/ This"), link("This"))]);
    let factory = DescriptionFactory::new(&tag_factory);
    let description = factory.create(contents, Some(&context())).unwrap();
    assert_eq!(contents, description.render(None).unwrap());
    tag_factory.assert_done();
}

#[test]
fn testDescriptionCanParseAStringContainingMultipleTags() {
    let contents = "This description has a {@link http://phpdoc.org/ This} another {@link http://phpdoc.org/ This2}";
    let tag_factory =
        TagFactoryDouble::returning(vec![(None, link("This")), (None, link("This2"))]);
    let factory = DescriptionFactory::new(&tag_factory);
    let description = factory.create(contents, Some(&context())).unwrap();
    assert_eq!(contents, description.render(None).unwrap());
    assert_eq!(
        "This description has a %1$s another %2$s",
        description.get_body_template()
    );
    tag_factory.assert_done();
}

#[test]
fn testIfSuperfluousStartingSpacesAreRemoved() {
    let tag_factory = TagFactoryDouble::never();
    let factory = DescriptionFactory::new(&tag_factory);
    let description_text = "This is a multiline
  description that you commonly
  see with tags.
      It does have a multiline code sample
      that should align, no matter what
  All spaces superfluous spaces on the
  second and later lines should be
  removed but the code sample should
  still be indented.";
    let expected_description = "This is a multiline
description that you commonly
see with tags.
    It does have a multiline code sample
    that should align, no matter what
All spaces superfluous spaces on the
second and later lines should be
removed but the code sample should
still be indented.";
    let description = factory.create(description_text, Some(&context())).unwrap();
    assert_eq!(expected_description, description.render(None).unwrap());
}

#[test]
fn testDescriptionWithBrokenInlineTags() {
    let contents = "This {@see $name} is a broken use case, but used in real life.";
    let tag_factory = TagFactoryDouble::returning(vec![(
        Some("@see $name"),
        Box::new(InvalidTag::create("$name", "see")),
    )]);
    let factory = DescriptionFactory::new(&tag_factory);
    let description: Description = factory.create(contents, Some(&context())).unwrap();
    assert_eq!(contents, description.render(None).unwrap());
    tag_factory.assert_done();
}
