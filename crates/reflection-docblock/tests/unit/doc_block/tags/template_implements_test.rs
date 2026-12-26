//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/TemplateImplementsTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::{Tag, TagWithType};
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::TemplateImplements;

use crate::common::object;

#[test]
fn testCreatedCorrectly() {
    let r#type = object("\\Type");
    let fixture = TemplateImplements::new(r#type.clone(), None);
    assert_eq!("template-implements", fixture.get_name());
    assert_eq!(Some(&r#type), fixture.get_type());
}

#[test]
fn testRendersCorrectly() {
    let fixture = TemplateImplements::new(object("\\Type"), None);
    assert_eq!(
        "@template-implements \\Type",
        (&fixture as &dyn Tag).render(None)
    );
}
