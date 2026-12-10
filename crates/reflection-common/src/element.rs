//! Port of phpDocumentor\Reflection\Element.php.
//!
//! Upstream: phpdocumentor/reflection-common src/Element.php

use crate::Fqsen;

/// An element of a project, such as a class or a function.
pub trait Element {
    /// Returns the Fqsen of the element.
    fn get_fqsen(&self) -> Fqsen;

    /// Returns the name of the element.
    fn get_name(&self) -> String;
}
