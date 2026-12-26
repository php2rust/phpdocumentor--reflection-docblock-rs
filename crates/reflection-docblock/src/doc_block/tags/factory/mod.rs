//! Port of `Tags\Factory\Factory` and `Tags\Factory\PHPStanFactory`, and
//! the factories of the typed tags, which read phpstan/phpdoc-parser's
//! tag nodes.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Factory/Factory.php src/DocBlock/Tags/Factory/PHPStanFactory.php

pub mod abstract_php_stan_factory;
pub mod method_factory;
pub mod method_parameter_factory;
pub mod param_factory;
pub mod template_factory;
pub mod typed_factories;

pub use abstract_php_stan_factory::AbstractPHPStanFactory;
pub use method_factory::MethodFactory;
pub use method_parameter_factory::MethodParameterFactory;
pub use param_factory::ParamFactory;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_type_resolver::Context;
use php2rs_phpstan_phpdoc_parser::ast::php_doc::{PhpDocTagNode, PhpDocTagValueNode};
use php2rs_phpstan_phpdoc_parser::ast::{AttributeValue, Attributes};
pub use template_factory::{TemplateCovariantFactory, TemplateFactory};
pub use typed_factories::{
    ExtendsFactory, ImplementsFactory, MixinFactory, PropertyFactory, PropertyReadFactory,
    PropertyWriteFactory, ReturnFactory, ThrowsFactory, VarFactory,
};

use crate::doc_block::description_factory::DescriptionFactory;
use crate::doc_block::tag::Tag;
use crate::exception::ASSERT_EXCEPTION;

/// `Tags\Factory\Factory`: makes a tag from a tag line (`@name body`).
pub trait Factory {
    /// `create($tagLine, $context)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` for a tag line that is not well
    /// formed; other errors of the tag's `create()`.
    fn create(&self, tag_line: &str, context: Option<&Context>) -> Result<Box<dyn Tag>, Thrown>;
}

/// `Tags\Factory\PHPStanFactory`: makes a tag from a parsed tag node.
///
/// PHP gives the description factory to the constructor; here it comes
/// with each call (it borrows the tag factory that holds this factory).
pub trait PHPStanFactory: Send + Sync {
    /// `create($node, $context)`.
    ///
    /// # Errors
    ///
    /// The errors of the type resolver and the description factory.
    fn create(
        &self,
        node: &PhpDocTagNode,
        context: &Context,
        descriptions: &DescriptionFactory<'_>,
    ) -> Result<Box<dyn Tag>, Thrown>;

    /// `supports($node, $context)`.
    fn supports(&self, node: &PhpDocTagNode, context: &Context) -> bool;
}

/// `$tagValue->getAttribute('description')` when it is a string (set by
/// `AbstractPHPStanFactory`), else `$tagValue->description`.
pub(crate) fn description_of<'a>(attributes: &'a Attributes, description: &'a str) -> &'a str {
    match attributes.get("description") {
        Some(AttributeValue::String(text)) => text,
        _ => description,
    }
}

/// The namespace of phpstan/phpdoc-parser's tag value nodes.
const PHP_DOC_NAMESPACE: &str = "PHPStan\\PhpDocParser\\Ast\\PhpDoc\\";

/// `Assert::isInstanceOf($tagValue, $expected)` failing: `expected` is
/// the class name without its namespace.
pub(crate) fn wrong_node(expected: &str, got: &PhpDocTagValueNode) -> Thrown {
    Thrown::new(
        ASSERT_EXCEPTION,
        format!(
            "Expected an instance of {PHP_DOC_NAMESPACE}{expected}. Got: {PHP_DOC_NAMESPACE}{}",
            got.class_name()
        ),
        0,
    )
}
