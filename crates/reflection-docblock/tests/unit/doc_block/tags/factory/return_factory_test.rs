//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/Factory/ReturnFactoryTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Return_;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::factory::ReturnFactory;
#[allow(unused_imports, reason = "some expectations name no type")]
use php2rs_phpdocumentor_type_resolver::Type;

use super::{give_type_resolver, supports_and_create};
#[allow(unused_imports, reason = "some expectations need no helper")]
use crate::common::{boxed, description, fqsen, object};

#[test]
fn testParamIsCreated() {
    let factory = ReturnFactory::new(give_type_resolver());
    let (supports, tag) = supports_and_create(&factory, "@return string");
    assert!(supports);
    assert_eq!(
        vec![boxed(Return_::new(Type::String, Some(description(""))))],
        vec![tag]
    );
}
