//! Upstream: phpdocumentor/reflection-docblock tests/integration/DocblockSeeTagResolvingTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::See;
use php2rs_phpdocumentor_type_resolver::Context;

use crate::common::{doc_block_factory, downcast};

#[test]
fn testResolvesSeeFQSENOfInlineTags() {
    let context = Context::new(
        "\\Project\\Sub\\Level",
        vec![
            (
                "Issue2425B".to_owned(),
                "\\Project\\Other\\Level\\Issue2425B".to_owned(),
            ),
            (
                "Aliased".to_owned(),
                "Project\\Other\\Level\\Issue2425C".to_owned(),
            ),
        ],
    );
    let docblock_string = "/**
 * Class summary.
 *
 * A description containing an inline {@see Issue2425B::bar()} tag
 * to a class inside of the project referenced via a use statement.
 *
 * And here is another inline {@see Aliased::bar()} tag to a class
 * aliased via a use statement.
 */";
    let docblock = doc_block_factory()
        .create(docblock_string, Some(&context), None)
        .unwrap();
    let see1 = downcast::<See>(docblock.get_description().get_tags()[0].as_ref());
    assert_eq!(
        "\\Project\\Other\\Level\\Issue2425B::bar()",
        see1.get_reference().to_string()
    );
}
