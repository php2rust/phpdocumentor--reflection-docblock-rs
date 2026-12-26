//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/Factory/MixinFactoryTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Mixin;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::factory::MixinFactory;
#[allow(unused_imports, reason = "some expectations name no type")]
use php2rs_phpdocumentor_type_resolver::Type;

use super::{give_type_resolver, supports_and_create};
#[allow(unused_imports, reason = "some expectations need no helper")]
use crate::common::{boxed, description, fqsen, object};

#[test]
fn testMixinIsCreated() {
    let factory = MixinFactory::new(give_type_resolver());
    let (supports, tag) = supports_and_create(&factory, "@mixin string");
    assert!(supports);
    assert_eq!(
        vec![boxed(Mixin::new(Type::String, Some(description(""))))],
        vec![tag]
    );
}
