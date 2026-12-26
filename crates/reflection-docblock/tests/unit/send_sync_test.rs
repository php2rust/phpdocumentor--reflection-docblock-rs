//! The factories and docblocks can be shared between threads (Symfony's
//! extractors keep them).
//!
//! Upstream: none

use php2rs_phpdocumentor_reflection_docblock::doc_block::standard_tag_factory::StandardTagFactory;
use php2rs_phpdocumentor_reflection_docblock::{DocBlock, DocBlockFactory};

const fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn factories_and_doc_blocks_are_send_and_sync() {
    assert_send_sync::<DocBlock>();
    assert_send_sync::<StandardTagFactory>();
    assert_send_sync::<DocBlockFactory>();
}
