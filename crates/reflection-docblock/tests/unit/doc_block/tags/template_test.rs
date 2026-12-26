//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/TemplateTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Template;
use php2rs_phpdocumentor_type_resolver::Type;

use crate::common::description;

#[test]
fn testTemplateCreatedCorrectly() {
    let fixture = Template::new(
        "myTemplate",
        Some(Type::String),
        Some(Type::Mixed),
        Some(description("")),
    );
    assert_eq!("template", fixture.get_name());
    assert_eq!("myTemplate", fixture.get_template_name());
    assert_eq!(Some(&Type::String), fixture.get_bound());
    assert_eq!(Some(&Type::Mixed), fixture.get_default());
}

#[test]
fn testRendersCorrectly() {
    let fixture = Template::new(
        "myTemplate",
        Some(Type::String),
        None,
        Some(description("")),
    );
    assert_eq!(
        "@template myTemplate of string",
        (&fixture as &dyn Tag).render(None)
    );
}
