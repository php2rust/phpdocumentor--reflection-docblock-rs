//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/Factory/PropertyWriteFactoryTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::PropertyWrite;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::factory::PropertyWriteFactory;
#[allow(unused_imports, reason = "some expectations name no type")]
use php2rs_phpdocumentor_type_resolver::Type;

use super::{give_type_resolver, supports_and_create};
#[allow(unused_imports, reason = "some expectations need no helper")]
use crate::common::{boxed, description, fqsen, object};

#[test]
fn testParamIsCreated() {
    let factory = PropertyWriteFactory::new(give_type_resolver());
    let (supports, tag) = supports_and_create(&factory, "@property-write string $var");
    assert!(supports);
    assert_eq!(
        vec![boxed(PropertyWrite::new(
            "var",
            Some(Type::String),
            Some(description(""))
        ))],
        vec![tag]
    );
}
