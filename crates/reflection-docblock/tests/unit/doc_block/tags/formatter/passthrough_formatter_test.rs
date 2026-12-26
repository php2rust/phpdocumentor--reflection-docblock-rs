//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/Formatter/PassthroughFormatterTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Generic;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::formatter::{
    Formatter, PassthroughFormatter,
};

use crate::common::description;

#[test]
fn testFormatterCallsToStringAndReturnsAStandardRepresentation() {
    let expected = "@unknown-tag This is a description";
    let fixture = PassthroughFormatter;
    assert_eq!(
        expected,
        fixture.format(
            &Generic::new("unknown-tag", Some(description("This is a description"))).unwrap()
        )
    );
}

#[test]
fn testFormatterToStringWithoutDescription() {
    let expected = "@unknown-tag";
    let fixture = PassthroughFormatter;
    assert_eq!(
        expected,
        fixture.format(&Generic::new("unknown-tag", None).unwrap())
    );
}
