//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/Factory/ImplementsFactoryTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Implements_;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::factory::ImplementsFactory;
#[allow(unused_imports, reason = "some expectations name no type")]
use php2rs_phpdocumentor_type_resolver::Type;

use super::{give_type_resolver, supports_and_create};
#[allow(unused_imports, reason = "some expectations need no helper")]
use crate::common::{boxed, description, fqsen, object};

#[test]
fn testImplementsIsCreated() {
    let factory = ImplementsFactory::new(give_type_resolver());
    let (supports, tag) = supports_and_create(&factory, "@implements SomeClass<OtherType>");
    assert!(supports);
    assert_eq!(
        vec![boxed(Implements_::new(
            Type::generic(Some(fqsen("\\SomeClass")), vec![object("\\OtherType")]).unwrap(),
            Some(description(""))
        ))],
        vec![tag]
    );
}
