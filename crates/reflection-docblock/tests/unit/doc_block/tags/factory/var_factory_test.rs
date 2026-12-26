//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/Factory/VarFactoryTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Var_;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::factory::VarFactory;
#[allow(unused_imports, reason = "some expectations name no type")]
use php2rs_phpdocumentor_type_resolver::Type;

use super::{give_type_resolver, supports_and_create};
#[allow(unused_imports, reason = "some expectations need no helper")]
use crate::common::{boxed, description, fqsen, object};

#[test]
fn testVarIsCreated() {
    let factory = VarFactory::new(give_type_resolver());
    let (supports, tag) = supports_and_create(&factory, "@var string $var");
    assert!(supports);
    assert_eq!(
        vec![boxed(Var_::new(
            "var",
            Some(Type::String),
            Some(description(""))
        ))],
        vec![tag]
    );
}
