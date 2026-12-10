//! Port of phpdocumentor/reflection-common: the FQSEN value object, the
//! location of an element in a file, and the interfaces that the
//! phpDocumentor reflection libraries share.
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
