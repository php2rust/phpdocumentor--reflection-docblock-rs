//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlockFactoryTest.php
//!
//! The Mockery `TagFactory` is [`TagFactoryDouble`]; the description
//! factory is always made from the tag factory.

#![expect(
    clippy::disallowed_types,
    reason = "the TagFactory trait takes services as `Arc`"
)]

use std::any::Any;
use std::cell::RefCell;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_phpdocumentor_reflection_docblock::doc_block::standard_tag_factory::TagHandler;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag_factory::TagFactory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::factory::Factory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::{Generic, Param};
use php2rs_phpdocumentor_reflection_docblock::{DocBlockFactory, DocCommentSource};
use php2rs_phpdocumentor_type_resolver::Context;
use rstest::rstest;

use crate::common::{boxed, context, description, doc_block_factory};

/// `m::mock(TagFactory::class)`: answers `tag` to `create()` and keeps
/// the contexts it was given.
struct TagFactoryDouble {
    tag: Option<Box<dyn Tag>>,
    contexts: RefCell<Vec<Option<Context>>>,
}

impl TagFactoryDouble {
    fn new(tag: Option<Box<dyn Tag>>) -> Self {
        Self {
            tag,
            contexts: RefCell::new(Vec::new()),
        }
    }
}

impl Factory for TagFactoryDouble {
    fn create(&self, _tag_line: &str, context: Option<&Context>) -> Result<Box<dyn Tag>, Thrown> {
        self.contexts.borrow_mut().push(context.cloned());
        Ok(self
            .tag
            .as_ref()
            .unwrap_or_else(|| panic!("unexpected call to create()"))
            .clone())
    }
}

impl TagFactory for TagFactoryDouble {
    fn add_parameter(&mut self, _name: &str, _value: Value) {
        panic!("not used by these tests")
    }

    fn add_service(&mut self, _service: Arc<dyn Any + Send + Sync>, _alias: &str) {
        panic!("not used by these tests")
    }

    fn register_tag_handler(
        &mut self,
        _tag_name: &str,
        _handler: TagHandler,
    ) -> Result<(), Thrown> {
        panic!("not used by these tests")
    }
}

/// `m::mock(ReflectionClass::class)` with `getDocComment()`.
struct ClassReflector(&'static str);

impl DocCommentSource for ClassReflector {
    fn get_doc_comment(&self) -> Option<String> {
        Some(self.0.to_owned())
    }
}

fn assert_simple_doc_block(docblock: &php2rs_phpdocumentor_reflection_docblock::DocBlock) {
    assert_eq!("This is a DocBlock", docblock.get_summary());
    assert_eq!(&description(""), docblock.get_description());
    assert_eq!(docblock.get_tags(), []);
    assert_eq!(Some(&context()), docblock.get_context());
    assert!(docblock.get_location().is_none());
}

#[test]
fn testCreateFactoryUsingFactoryMethod() {
    let _fixture: DocBlockFactory = doc_block_factory();
}

#[test]
fn testCreateDocBlockFromReflection() {
    let fixture = DocBlockFactory::new(TagFactoryDouble::new(None));

    let class_reflector = ClassReflector("/** This is a DocBlock */");
    let docblock = fixture.create_from(&class_reflector, None, None).unwrap();

    assert_simple_doc_block(&docblock);
}

#[test]
fn testCreateDocBlockFromStringWithDocComment() {
    let fixture = DocBlockFactory::new(TagFactoryDouble::new(None));

    let docblock = fixture
        .create("/** This is a DocBlock */", None, None)
        .unwrap();

    assert_simple_doc_block(&docblock);
}

#[test]
fn testCreateDocBlockFromStringWithoutDocComment() {
    let fixture = DocBlockFactory::new(TagFactoryDouble::new(None));

    let docblock = fixture.create("This is a DocBlock", None, None).unwrap();

    assert_simple_doc_block(&docblock);
}

#[rstest]
#[case::summary_only("This is a DocBlock", "This is a DocBlock", "")]
#[case::summary_with_two_sentences(
    "This is a DocBlock. This should still be summary.",
    "This is a DocBlock. This should still be summary.",
    ""
)]
#[case::summary_and_description(
    "This is a DocBlock.\nThis should be a Description.",
    "This is a DocBlock.",
    "This should be a Description."
)]
#[case::multiline_summary(
    "This is a\nmultiline Summary.\nThis should be a Description.",
    "This is a\nmultiline Summary.",
    "This should be a Description."
)]
#[case::summary_without_dot_with_whiteline(
    "This is a Summary without dot but with a whiteline\n\nThis should be a Description.",
    "This is a Summary without dot but with a whiteline",
    "This should be a Description."
)]
#[case::summary_with_dot_and_whiteline(
    "This is a Summary with dot and with a whiteline.\n\nThis should be a Description.",
    "This is a Summary with dot and with a whiteline.",
    "This should be a Description."
)]
fn testSummaryAndDescriptionAreSeparated(
    #[case] given: &str,
    #[case] summary: &str,
    #[case] description: &str,
) {
    let fixture = DocBlockFactory::new(TagFactoryDouble::new(None));

    let docblock = fixture.create(given, None, None).unwrap();

    assert_eq!(
        (summary, &self::description(description)),
        (docblock.get_summary(), docblock.get_description())
    );
}

#[test]
fn testDescriptionsRetainFormatting() {
    let fixture = DocBlockFactory::new(TagFactoryDouble::new(None));

    let given = "/**
 * This is a summary.
 * This is a multiline Description
 * that contains a code block.
 *
 *     See here: a CodeBlock
 */";

    let description =
        "This is a multiline Description\nthat contains a code block.\n\n    See here: a CodeBlock";

    let docblock = fixture.create(given, None, None).unwrap();

    assert_eq!(&self::description(description), docblock.get_description());
}

#[test]
fn testTagsAreInterpretedUsingFactory() {
    let tag = boxed(Generic::new("mock", None).unwrap());
    let fixture = DocBlockFactory::new(TagFactoryDouble::new(Some(tag.clone())));

    let given = "/**
 * This is a summary.
 *
 * @author Mike van Riel <me@mikevanriel.com> This is with
 *   multiline description.
 */";

    let docblock = fixture.create(given, Some(&context()), None).unwrap();

    assert_eq!(vec![tag], docblock.get_tags());
    assert!(
        fixture
            .tag_factory()
            .contexts
            .borrow()
            .iter()
            .all(Option::is_some)
    );
}

#[test]
fn testTagsWithContextNamespace() {
    let fixture = DocBlockFactory::new(TagFactoryDouble::new(Some(boxed(Param::new(
        Some("param"),
        None,
        false,
        None,
        false,
    )))));
    let context = Context::new("MyNamespace", Vec::new());

    let _docblock = fixture
        .create("/** @param MyType $param */", Some(&context), None)
        .unwrap();

    assert_eq!(
        vec![Some(context)],
        *fixture.tag_factory().contexts.borrow()
    );
}
