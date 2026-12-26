//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/TemplateExtendsTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::{Tag, TagWithType};
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::TemplateExtends;

use crate::common::object;

#[test]
fn testExtendsCreatedCorrectly() {
    let r#type = object("\\Type");
    let fixture = TemplateExtends::new(r#type.clone(), None);
    assert_eq!("template-extends", fixture.get_name());
    assert_eq!(Some(&r#type), fixture.get_type());
}

#[test]
fn testRendersCorrectly() {
    let fixture = TemplateExtends::new(object("\\Type"), None);
    assert_eq!(
        "@template-extends \\Type",
        (&fixture as &dyn Tag).render(None)
    );
}
