//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlockTest.php
//!
//! The Mockery tags are `Generic` tags with the names the mocks answer.

use std::ptr;

use php2rs_phpdocumentor_reflection_common::Location;
use php2rs_phpdocumentor_reflection_docblock::DocBlock;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::{
    Author, Deprecated, Generic, Return_, Var_,
};
use php2rs_phpdocumentor_type_resolver::{Context, Type};

use crate::common::{boxed, description};

#[expect(
    clippy::unwrap_used,
    reason = "a test helper; it panics as a test does"
)]
fn named(name: &str) -> Box<dyn Tag> {
    boxed(Generic::new(name, None).unwrap())
}

fn doc_block(summary: &str, tags: Vec<Box<dyn Tag>>) -> DocBlock {
    DocBlock::new(summary, None, tags, None, None, false, false)
}

/// The addresses of tags, to compare them by identity (`assertSame`).
fn addresses<'a>(tags: impl IntoIterator<Item = &'a dyn Tag>) -> Vec<*const ()> {
    tags.into_iter()
        .map(|tag| ptr::from_ref(tag).cast::<()>())
        .collect()
}

#[test]
fn testDocBlockCanHaveASummary() {
    let summary = "This is a summary";

    let fixture = doc_block(summary, Vec::new());

    assert_eq!(summary, fixture.get_summary());
}

#[test]
fn testDocBlockCanHaveEllipsisInSummary() {
    let summary = "This is a short (...) description.";

    let fixture = doc_block(summary, Vec::new());

    assert_eq!(summary, fixture.get_summary());
}

#[test]
fn testDocBlockCanHaveADescription() {
    let description = description("");

    let fixture = DocBlock::new(
        "",
        Some(description.clone()),
        Vec::new(),
        None,
        None,
        false,
        false,
    );

    assert_eq!(&description, fixture.get_description());
}

#[test]
fn testDocBlockCanHaveTags() {
    let tags = vec![named("mock")];

    let fixture = doc_block("", tags.clone());

    assert_eq!(tags, fixture.get_tags());
}

#[test]
fn testFindTagsInDocBlockByName() {
    let fixture = doc_block(
        "",
        vec![named("abc"), named("abcd"), named("ab"), named("abcd")],
    );
    let tags = fixture.get_tags();

    assert_eq!(
        addresses([tags[1].as_ref(), tags[3].as_ref()]),
        addresses(fixture.get_tags_by_name("abcd"))
    );
    assert_eq!(0, fixture.get_tags_by_name("Ebcd").len());
}

#[test]
fn testFindTagsWithTypeInDocBlockByName() {
    let tag1 = boxed(Var_::new("foo", Some(Type::String), None));
    let tag2 = boxed(Var_::new("bar", Some(Type::String), None));
    let tag3 = boxed(Return_::new(Type::String, None));
    let tag4 = boxed(Author::new("lall", "").unwrap());

    let fixture = doc_block("", vec![tag1, tag2, tag3, tag4]);
    let stored = fixture.get_tags();
    let with_type = |name| {
        addresses(
            fixture
                .get_tags_with_type_by_name(name)
                .into_iter()
                .map(|tag| tag as &dyn Tag),
        )
    };

    assert_eq!(
        addresses([stored[0].as_ref(), stored[1].as_ref()]),
        with_type("var")
    );
    assert_eq!(addresses([stored[2].as_ref()]), with_type("return"));
    assert_eq!(Vec::<*const ()>::new(), with_type("author"));
}

#[test]
fn testCheckIfThereAreTagsWithAGivenName() {
    let fixture = doc_block("", vec![named("abc"), named("abcd"), named("ab")]);

    assert!(fixture.has_tag("abcd"));
    assert!(!fixture.has_tag("Ebcd"));
}

#[test]
fn testDocBlockKnowsInWhichNamespaceItIsAndWhichAliasesThereAre() {
    let context = Context::new("", Vec::new());

    let fixture = DocBlock::new(
        "",
        None,
        Vec::new(),
        Some(context.clone()),
        None,
        false,
        false,
    );

    assert_eq!(Some(&context), fixture.get_context());
}

#[test]
fn testDocBlockKnowsAtWhichLineItIs() {
    let location = Location::new(10, 0);

    let fixture = DocBlock::new("", None, Vec::new(), None, Some(location), false, false);

    assert_eq!(Some(&location), fixture.get_location());
}

#[test]
fn testDocBlockIsNotATemplateByDefault() {
    let fixture = DocBlock::new("", None, Vec::new(), None, None, false, false);

    assert_eq!(
        (false, false),
        (fixture.is_template_start(), fixture.is_template_end())
    );
}

#[test]
fn testDocBlockKnowsIfItIsTheStartOfADocBlockTemplate() {
    let fixture = DocBlock::new("", None, Vec::new(), None, None, true, false);

    assert!(fixture.is_template_start());
}

#[test]
fn testDocBlockKnowsIfItIsTheEndOfADocBlockTemplate() {
    let fixture = DocBlock::new("", None, Vec::new(), None, None, false, true);

    assert!(fixture.is_template_end());
}

#[test]
fn testRemoveTag() {
    let some_tag = boxed(Deprecated::new(None, None).unwrap());
    let another_tag = boxed(Deprecated::new(None, None).unwrap());

    let mut fixture = doc_block("", vec![some_tag]);

    assert_eq!(1, fixture.get_tags().len());

    fixture.remove_tag(another_tag.as_ref());

    assert_eq!(1, fixture.get_tags().len());

    let some_tag: *const dyn Tag = fixture.get_tags()[0].as_ref();
    fixture.remove_tag(some_tag);

    assert_eq!(0, fixture.get_tags().len());
}
