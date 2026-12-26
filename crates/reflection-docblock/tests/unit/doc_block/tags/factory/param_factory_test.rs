//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/Factory/ParamFactoryTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::factory::ParamFactory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::{InvalidTag, Param};
use php2rs_phpdocumentor_type_resolver::Type;
use rstest::rstest;

use super::{give_type_resolver, supports_and_create};
use crate::common::{boxed, description, object};

fn param(name: &str, r#type: Type, text: &str) -> Box<dyn Tag> {
    boxed(Param::new(
        Some(name),
        Some(r#type),
        false,
        Some(description(text)),
        false,
    ))
}

#[rstest]
#[case::typed("@param string $var", param("var", Type::String, ""))]
#[case::untyped_with_description(
    "@param $param8 Description 4",
    param("param8", Type::Mixed, "Description 4")
)]
#[case::untyped("@param $param9", param("param9", Type::Mixed, ""))]
#[case::string_value(
    "@param 'GET'|SomeClass $arg My Description",
    param("arg", Type::compound(vec![Type::StringValue("GET".to_owned()), object("\\SomeClass")]), "My Description")
)]
#[case::integer_value(
    "@param 8|SomeClass $arg My Description",
    param("arg", Type::compound(vec![Type::IntegerValue(8), object("\\SomeClass")]), "My Description")
)]
#[case::offset_access(
    "@param array[\\Illuminate\\Notifications\\Channels\\Notification] $notification",
    boxed(InvalidTag::create(
        "array[\\Illuminate\\Notifications\\Channels\\Notification] $notification",
        "param"
    ))
)]
fn testParamIsCreated(#[case] input: &str, #[case] expected: Box<dyn Tag>) {
    let factory = ParamFactory::new(give_type_resolver());
    let (supports, tag) = supports_and_create(&factory, input);
    assert!(supports);
    assert_eq!(vec![expected], vec![tag]);
}
