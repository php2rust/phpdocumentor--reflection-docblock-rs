//! An unofficial Rust port of
//! [phpdocumentor/reflection-common](https://github.com/phpDocumentor/ReflectionCommon)
//! 2.2.1: names and locations of PHP code elements, and the interfaces that the
//! phpDocumentor libraries share.
//!
//! ```
//! use php2rs_phpdocumentor_reflection_common::{Fqsen, Location};
//!
//! let method = Fqsen::new(r"\App\Mailer::send()")?;
//! assert_eq!(method.get_name(), "send");
//! assert_eq!(method.to_string(), r"\App\Mailer::send()");
//! assert!(Fqsen::new("not a name").is_err());
//!
//! assert_eq!(Location::new(12, 0).get_line_number(), 12);
//! # Ok::<(), php2rs_compatibility_tools::value::Thrown>(())
//! ```
//!
//! An FQSEN is a "fully qualified structural element name" (PSR-5): the full name
//! of a class, method, property, constant or function.
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/phpdocumentor--reflection-docblock-rs/blob/main/docs/differences.md
//!
//! The PHP namespace `phpDocumentor\Reflection` is the crate root.
//!
//! Upstream: none

mod element;
mod file;
mod fqsen;
mod location;
mod project;
mod project_factory;

pub use element::Element;
pub use file::File;
pub use fqsen::Fqsen;
pub use location::Location;
pub use project::Project;
pub use project_factory::ProjectFactory;
