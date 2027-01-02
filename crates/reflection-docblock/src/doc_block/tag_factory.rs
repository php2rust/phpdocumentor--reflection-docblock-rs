//! Port of `DocBlock\TagFactory`: a [`Factory`] that can be given
//! parameters, services and tag handlers.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/TagFactory.php

#![expect(
    clippy::disallowed_types,
    reason = "PHP shares services between tags; tests compare them by identity"
)]

use std::any::Any;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Thrown, Value};

use crate::doc_block::standard_tag_factory::TagHandler;
use crate::doc_block::tags::factory::Factory;

/// `DocBlock\TagFactory`: a [`Factory`] that can be given parameters, services
/// and tag handlers.
pub trait TagFactory: Factory {
    /// `addParameter($name, $value)`: a value given to a tag's `create()`
    /// by parameter name.
    fn add_parameter(&mut self, name: &str, value: Value);

    /// `addService($service, $alias)`: an object given to a tag's
    /// `create()` by class name. PHP's default alias is the class of the
    /// service; here the alias is always given.
    fn add_service(&mut self, service: Arc<dyn Any + Send + Sync>, alias: &str);

    /// `registerTagHandler($tagName, $handler)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` for an empty tag name or a
    /// namespaced one that is not fully qualified.
    fn register_tag_handler(&mut self, tag_name: &str, handler: TagHandler) -> Result<(), Thrown>;
}
