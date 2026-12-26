//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/SerializerTest.php

use php2rs_phpdocumentor_reflection_docblock::DocBlock;
use php2rs_phpdocumentor_reflection_docblock::doc_block::serializer::Serializer;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Generic;

use crate::common::description;

#[expect(
    clippy::unwrap_used,
    reason = "a test helper; it panics as a test does"
)]
fn doc_block() -> DocBlock {
    DocBlock::new(
        "This is a summary",
        Some(description("This is a description")),
        vec![Box::new(
            Generic::new(
                "unknown-tag",
                Some(description("Test description for the unknown tag")),
            )
            .unwrap(),
        )],
        None,
        None,
        false,
        false,
    )
}

#[test]
fn testReconstructsADocCommentFromADocBlock() {
    let expected = "/**
 * This is a summary
 *
 * This is a description
 *
 * @unknown-tag Test description for the unknown tag
 */";
    let fixture = Serializer::default();
    assert_eq!(expected, fixture.get_doc_comment(&doc_block()));
}

#[test]
fn testAddPrefixToDocBlock() {
    let expected = "aa/**
aa * This is a summary
aa *
aa * This is a description
aa *
aa * @unknown-tag Test description for the unknown tag
aa */";
    let fixture = Serializer::new(2, "a", true, None, None, "\n");
    assert_eq!(expected, fixture.get_doc_comment(&doc_block()));
}

#[test]
fn testAddPrefixToDocBlockExceptFirstLine() {
    let expected = "/**
aa * This is a summary
aa *
aa * This is a description
aa *
aa * @unknown-tag Test description for the unknown tag
aa */";
    let fixture = Serializer::new(2, "a", false, None, None, "\n");
    assert_eq!(expected, fixture.get_doc_comment(&doc_block()));
}

#[test]
fn testWordwrapsAroundTheGivenAmountOfCharacters() {
    let expected = "/**
 * This is a
 * summary
 *
 * This is a
 * description
 *
 * @unknown-tag
 * Test
 * description
 * for the
 * unknown tag
 */";
    let fixture = Serializer::new(0, "", true, Some(15), None, "\n");
    assert_eq!(expected, fixture.get_doc_comment(&doc_block()));
}

#[test]
fn testNoExtraSpacesAfterTagRemoval() {
    let expected = "/**
 * @unknown-tag
 */";
    let expected_after_remove = "/**
 */";
    let fixture = Serializer::new(0, "", true, Some(15), None, "\n");
    let generic_tag: Box<dyn Tag> = Box::new(Generic::new("unknown-tag", None).unwrap());
    let mut doc_block = DocBlock::new("", None, vec![generic_tag], None, None, false, false);
    assert_eq!(expected, fixture.get_doc_comment(&doc_block));

    let generic_tag: *const dyn Tag = doc_block.get_tags()[0].as_ref();
    doc_block.remove_tag(generic_tag);
    assert_eq!(expected_after_remove, fixture.get_doc_comment(&doc_block));
}
