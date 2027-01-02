//! An unofficial Rust port of
//! [phpdocumentor/reflection-docblock](https://github.com/phpDocumentor/ReflectionDocBlock)
//! 6.0.3: the summary, description and tags of a PHP doc comment.
//!
//! ```
//! use php2rs_phpdocumentor_reflection_docblock::DocBlockFactory;
//!
//! let comment = r"/**
//!  * Sends a message.
//!  *
//!  * @param string $text The text.
//!  * @return bool
//!  */";
//! let factory = DocBlockFactory::create_instance(Vec::new())?;
//! let docblock = factory.create(comment, None, None)?;
//!
//! assert_eq!(docblock.get_summary(), "Sends a message.");
//! assert!(docblock.has_tag("return"));
//! let parameters = docblock.get_tags_with_type_by_name("param");
//! assert_eq!(parameters[0].get_type().expect("a type").to_string(), "string");
//! # Ok::<(), php2rs_compatibility_tools::value::Thrown>(())
//! ```
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/phpdocumentor--reflection-docblock-rs/blob/main/docs/differences.md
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
