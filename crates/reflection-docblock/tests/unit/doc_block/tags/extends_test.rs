//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/ExtendsTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::{Tag, TagWithType};
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Extends_;

use crate::common::object;

#[test]
fn testExtendsCreatedCorrectly() {
    let r#type = object("\\Type");
    let fixture = Extends_::new(r#type.clone(), None);
    assert_eq!("extends", fixture.get_name());
    assert_eq!(Some(&r#type), fixture.get_type());
}

#[test]
fn testRendersCorrectly() {
    let fixture = Extends_::new(object("\\Type"), None);
    assert_eq!("@extends \\Type", (&fixture as &dyn Tag).render(None));
}
