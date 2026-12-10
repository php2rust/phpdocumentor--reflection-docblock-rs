//! Port of phpdocumentor/type-resolver: PHPDoc type expressions
//! (`string|int[]`, `array<string, Foo>`) parsed into [`Type`] values.
//!
//! Upstream: none

mod context;
mod fqsen_resolver;
mod type_resolver;
pub mod types;

pub use context::Context;
pub use fqsen_resolver::FqsenResolver;
pub use type_resolver::{KeywordConstructor, TypeResolver};
pub use types::Type;
