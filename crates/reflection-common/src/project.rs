//! Port of phpDocumentor\Reflection\Project.php.
//!
//! Upstream: phpdocumentor/reflection-common src/Project.php

/// Interface for project. Since the definition of a project can be
/// different per factory this interface will be small.
pub trait Project {
    /// Returns the name of the project.
    fn get_name(&self) -> String;
}
