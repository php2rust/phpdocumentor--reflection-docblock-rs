//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/DescriptionTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::description::Description;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Generic;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::formatter::Formatter;

use crate::common::description;

#[expect(
    clippy::unwrap_used,
    reason = "a test helper; it panics as a test does"
)]
fn internal() -> Vec<Box<dyn Tag>> {
    vec![Box::new(
        Generic::new("internal", Some(description("significant "))).unwrap(),
    )]
}

#[expect(
    clippy::unwrap_used,
    reason = "a test helper; it panics as a test does"
)]
fn join_columns() -> Vec<Box<dyn Tag>> {
    vec![
        Box::new(
            Generic::new(
                "JoinColumn",
                Some(description(
                    "(name=\"column_id\", referencedColumnName=\"id\")",
                )),
            )
            .unwrap(),
        ),
        Box::new(
            Generic::new(
                "JoinColumn",
                Some(description(
                    "(name=\"column_id_2\", referencedColumnName=\"id\")",
                )),
            )
            .unwrap(),
        ),
    ]
}

/// The `PassthroughFormatter` mock, which answers `@internal significant`.
struct InternalFormatter;

impl Formatter for InternalFormatter {
    fn format(&self, tag: &dyn Tag) -> String {
        assert_eq!("internal", tag.get_name());
        "@internal significant".to_owned()
    }
}

#[test]
fn testDescriptionCanRenderUsingABodyWithPlaceholdersAndTags() {
    let body = "This is a %1$s body.";
    let expected = "This is a {@internal significant} body.";
    let fixture = Description::new(body, internal());
    // without formatter (thus the PassthroughFormatter by default)
    assert_eq!(expected, fixture.render(None).unwrap());
    // with a custom formatter
    assert_eq!(expected, fixture.render(Some(&InternalFormatter)).unwrap());
}

#[test]
fn testDescriptionCanBeCastToString() {
    let body = "This is a %1$s body.";
    let expected = "This is a {@internal significant} body.";
    let fixture = Description::new(body, internal());
    assert_eq!(expected, fixture.to_string());
}

#[test]
fn testDescriptionTagsGetter() {
    let body = "@JoinTable(name=\"table\", joinColumns=%1$s, inverseJoinColumns=%2$s)";
    let tags = join_columns();
    let fixture = Description::new(body, tags.clone());
    assert_eq!(2, fixture.get_tags().len());
    let actual_tags = fixture.get_tags();
    assert_eq!(tags.as_slice(), actual_tags);
}

#[test]
fn testDescriptionBodyTemplateGetter() {
    let body =
        "See https://github.com/phpDocumentor/ReflectionDocBlock/pull/171 for more information";
    let fixture = Description::new(body, Vec::new());
    assert_eq!(body, fixture.get_body_template());
}

#[test]
fn testDescriptionMultipleTagsCanBeCastToString() {
    let body = "@JoinTable(name=\"table\", joinColumns=%1$s, inverseJoinColumns=%2$s)";
    let fixture = Description::new(body, join_columns());
    let expected = "@JoinTable(name=\"table\", joinColumns={@JoinColumn (name=\"column_id\", referencedColumnName=\"id\")}, inverseJoinColumns={@JoinColumn (name=\"column_id_2\", referencedColumnName=\"id\")})";
    assert_eq!(expected, fixture.to_string());
}

#[test]
fn testDescriptionWithEscapedCharactersAndNoTagsCanBeCastToString() {
    // % chars are escaped in DescriptionFactory::create
    let body = "{%% for user in users %%}
    {{ user.name }}
{%% endfor %%}';";
    let expected = "{% for user in users %}
    {{ user.name }}
{% endfor %}';";
    let fixture = Description::new(body, Vec::new());
    assert_eq!(expected, fixture.to_string());
}
