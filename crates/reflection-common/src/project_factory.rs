//! Port of phpDocumentor\Reflection\ProjectFactory.php.
//!
//! Upstream: phpdocumentor/reflection-common src/ProjectFactory.php

use crate::{File, Project};

/// Interface for project factories. A project factory shall convert a set
/// of files into an object implementing the Project interface.
pub trait ProjectFactory {
    /// The project type the factory creates.
    type Project: Project;

    /// Creates a project from the set of files.
    fn create(&self, name: &str, files: &[&dyn File]) -> Self::Project;
}
