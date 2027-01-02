//! An unofficial Rust port of
//! [phpdocumentor/type-resolver](https://github.com/phpDocumentor/TypeResolver)
//! 2.1.0: PHPDoc type expressions such as `array<string, Foo>` to type values,
//! with the full names of the classes.
//!
//! ```
//! use php2rs_phpdocumentor_type_resolver::{Context, Type, TypeResolver};
//!
//! // The namespace and the `use` statements of the PHP file.
//! let uses = vec![("Uuid".to_owned(), r"Ramsey\Uuid\Uuid".to_owned())];
//! let context = Context::new(r"App\Model", uses);
//!
//! let resolver = TypeResolver::default();
//! let ty = resolver.resolve("array<int, Uuid>|null", Some(&context))?;
//! assert!(matches!(ty, Type::Compound(_)));
//! assert_eq!(ty.to_string(), r"array<int, \Ramsey\Uuid\Uuid>|null");
//! # Ok::<(), php2rs_compatibility_tools::value::Thrown>(())
//! ```
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/phpdocumentor--reflection-docblock-rs/blob/main/docs/differences.md
//!
//! Upstream: none

mod context;
mod context_factory;
mod fqsen_resolver;
mod stack;
mod type_resolver;
pub mod types;

pub use context::Context;
pub use context_factory::{ContextFactory, ReflectionClass, Reflector};
pub use fqsen_resolver::FqsenResolver;
pub use type_resolver::{KeywordConstructor, TypeResolver};
pub use types::Type;
