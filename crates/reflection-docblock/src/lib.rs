//! Port of phpdocumentor/reflection-docblock: reads the summary,
//! description and tags of a PHP doc comment.
//!
//! Upstream: none

pub mod assert;
pub mod doc_block;
pub mod doc_block_factory;
pub mod exception;
pub mod php;
mod stack;
pub mod utils;

pub use doc_block::DocBlock;
pub use doc_block_factory::{DocBlockFactory, DocCommentSource};
