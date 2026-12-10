//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/Factory/TemplateCovariantFactoryTest.php

use reflection_docblock::doc_block::tags::TemplateCovariant;
use reflection_docblock::doc_block::tags::factory::TemplateCovariantFactory;
use rstest::rstest;
use type_resolver::Type;

use super::{give_type_resolver, supports_and_create};
use crate::common::{boxed, description, object};

#[rstest]
#[case::keyword(
    "@template-covariant string",
    TemplateCovariant::new(Type::String, Some(description("")))
)]
#[case::description(
    "@template-covariant SomeClass Description",
    TemplateCovariant::new(object("\\SomeClass"), Some(description("Description")))
)]
#[case::class(
    "@template-covariant SomeClass",
    TemplateCovariant::new(object("\\SomeClass"), Some(description("")))
)]
fn testTemplateCovariantIsCreated(#[case] input: &str, #[case] expected: TemplateCovariant) {
    let factory = TemplateCovariantFactory::new(give_type_resolver());
    let (supports, tag) = supports_and_create(&factory, input);
    assert!(supports);
    assert_eq!(vec![boxed(expected)], vec![tag]);
}
