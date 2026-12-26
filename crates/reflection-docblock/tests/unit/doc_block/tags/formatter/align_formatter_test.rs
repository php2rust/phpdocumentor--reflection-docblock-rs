//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/Formatter/AlignFormatterTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::formatter::{
    AlignFormatter, Formatter,
};
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::{Link, Param, Version};
use php2rs_phpdocumentor_type_resolver::Type;

use crate::common::{boxed, description};

#[test]
fn testFormatterCallsToStringAndReturnsAStandardRepresentation() {
    let tags: Vec<Box<dyn Tag>> = vec![
        boxed(Param::new(
            Some("foobar"),
            Some(Type::String),
            false,
            None,
            false,
        )),
        boxed(Version::new(Some("1.2.0"), None).unwrap()),
        boxed(Link::new(
            "http://www.example.com",
            Some(description("Examples")),
        )),
    ];
    let fixture = AlignFormatter::new(&tags);
    let expected = vec![
        "@param   string $foobar",
        "@version 1.2.0",
        "@link    http://www.example.com Examples",
    ];
    let formatted: Vec<String> = tags
        .iter()
        .map(|tag| fixture.format(tag.as_ref()))
        .collect();
    assert_eq!(expected, formatted);
}
