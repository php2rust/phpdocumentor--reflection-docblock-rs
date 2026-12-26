//! Helpers for the tests.
//!
//! Upstream: none

#![expect(
    clippy::unwrap_used,
    reason = "test helpers may panic, as test functions may"
)]
#![allow(dead_code, reason = "each test file uses some of the helpers")]

use std::any::type_name;

use php2rs_phpdocumentor_reflection_common::Fqsen;
use php2rs_phpdocumentor_reflection_docblock::DocBlockFactory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::description::Description;
use php2rs_phpdocumentor_reflection_docblock::doc_block::standard_tag_factory::StandardTagFactory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::formatter::Formatter;
use php2rs_phpdocumentor_type_resolver::{Context, FqsenResolver, Type};

/// `new Fqsen($fqsen)`.
pub fn fqsen(fqsen: &str) -> Fqsen {
    Fqsen::new(fqsen).unwrap()
}

/// `new Object_(new Fqsen($fqsen))`.
pub fn object(fqsen: &str) -> Type {
    Type::object(Some(self::fqsen(fqsen))).unwrap()
}

/// `new Description($text)`.
pub fn description(text: &str) -> Description {
    Description::new(text, Vec::new())
}

/// `new Context('')`.
pub fn context() -> Context {
    Context::new("", Vec::new())
}

/// `DocBlockFactory::createInstance()`.
pub fn doc_block_factory() -> DocBlockFactory {
    DocBlockFactory::create_instance(Vec::new()).unwrap()
}

/// `StandardTagFactory::createInstance(new FqsenResolver())`.
pub fn tag_factory() -> StandardTagFactory {
    StandardTagFactory::create_instance(FqsenResolver::new())
}

/// `$tag` as a `T` (`assertInstanceOf`).
pub fn downcast<T: Tag>(tag: &dyn Tag) -> &T {
    tag.downcast_ref::<T>()
        .unwrap_or_else(|| panic!("expected a {}, got {tag:?}", type_name::<T>()))
}

/// A boxed tag, for lists of expected tags.
pub fn boxed<T: Tag>(tag: T) -> Box<dyn Tag> {
    Box::new(tag)
}

/// A formatter that renders every tag as `Rendered output` (PHP mocks
/// `Formatter::format()` with that answer).
#[derive(Debug, Clone, Copy, Default)]
pub struct RenderedOutput;

impl Formatter for RenderedOutput {
    fn format(&self, _tag: &dyn Tag) -> String {
        "Rendered output".to_owned()
    }
}
