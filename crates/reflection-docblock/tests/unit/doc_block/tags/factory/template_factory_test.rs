//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/Factory/TemplateFactoryTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Template;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::factory::TemplateFactory;
use php2rs_phpdocumentor_type_resolver::Type;
use rstest::rstest;

use super::{give_type_resolver, supports_and_create};
use crate::common::{boxed, description, object};

#[rstest]
#[case::name_only(
    "@template T",
    Template::new("T", Some(Type::Mixed), Some(Type::Mixed), Some(description("")))
)]
#[case::bound(
    "@template T of SomeClass Description",
    Template::new(
        "T",
        Some(object("\\SomeClass")),
        Some(Type::Mixed),
        Some(description("Description"))
    )
)]
#[case::default(
    "@template T of SomeClass = Default",
    Template::new(
        "T",
        Some(object("\\SomeClass")),
        Some(object("\\Default")),
        Some(description(""))
    )
)]
fn testTemplateIsCreated(#[case] input: &str, #[case] expected: Template) {
    let factory = TemplateFactory::new(give_type_resolver());
    let (supports, tag) = supports_and_create(&factory, input);
    assert!(supports);
    assert_eq!(vec![boxed(expected)], vec![tag]);
}
