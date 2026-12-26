//! Port of `TagFactoryTestCase`, the base of the factory tests.
//!
//! PHP mocks the description factory to return `new Description($text)`;
//! a real description factory does the same for texts without inline
//! tags.
//!
//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/Factory/TagFactoryTestCase.php

mod abstract_php_stan_factory_test;
mod extends_factory_test;
mod implements_factory_test;
mod method_factory_test;
mod mixin_factory_test;
mod param_factory_test;
mod property_factory_test;
mod property_read_factory_test;
mod property_write_factory_test;
mod return_factory_test;
mod template_covariant_factory_test;
mod template_factory_test;
mod throws_factory_test;
mod var_factory_test;

use php2rs_phpdocumentor_reflection_docblock::doc_block::description_factory::DescriptionFactory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::factory::PHPStanFactory;
use php2rs_phpdocumentor_type_resolver::{Context, FqsenResolver, TypeResolver};
use php2rs_phpstan_phpdoc_parser::ParserConfig;
use php2rs_phpstan_phpdoc_parser::ast::php_doc::{PhpDocTagNode, PhpDocTagValueNode};
use php2rs_phpstan_phpdoc_parser::ast::{AttributeValue, Node};
use php2rs_phpstan_phpdoc_parser::lexer::Lexer;
use php2rs_phpstan_phpdoc_parser::parser::{
    ConstExprParser, PhpDocParser, TokenIterator, TypeParser,
};

use crate::common::tag_factory;

/// `parseTag($tag)`.
pub fn parse_tag(tag: &str) -> PhpDocTagNode {
    let config = ParserConfig::new(true, true, false);
    let lexer = Lexer::new(config);
    let const_parser = ConstExprParser::new(config);
    let php_doc_parser = PhpDocParser::new(
        config,
        TypeParser::new(config, const_parser.clone()),
        const_parser,
    );
    let mut tag_node = php_doc_parser.parse_tag(&mut TokenIterator::new(lexer.tokenize(tag), 0));
    if let Some(description) = description(&tag_node.value) {
        tag_node
            .value
            .set_attribute("description", Some(AttributeValue::String(description)));
    }
    tag_node
}

/// `$value->description`, for the value nodes these tests parse.
fn description(value: &PhpDocTagValueNode) -> Option<String> {
    Some(
        match value {
            PhpDocTagValueNode::Param(node) => &node.description,
            PhpDocTagValueNode::TypelessParam(node) => &node.description,
            PhpDocTagValueNode::Var(node) => &node.description,
            PhpDocTagValueNode::Return(node) => &node.description,
            PhpDocTagValueNode::Throws(node) => &node.description,
            PhpDocTagValueNode::Mixin(node) => &node.description,
            PhpDocTagValueNode::Extends(node) => &node.description,
            PhpDocTagValueNode::Implements(node) => &node.description,
            PhpDocTagValueNode::Property(node) => &node.description,
            PhpDocTagValueNode::Method(node) => &node.description,
            PhpDocTagValueNode::Template(node) => &node.description,
            _ => return None,
        }
        .clone(),
    )
}

/// `giveTypeResolver()`.
pub fn give_type_resolver() -> TypeResolver {
    TypeResolver::new(Some(FqsenResolver::new()))
}

/// `new Context('global')`.
pub fn global_context() -> Context {
    Context::new("global", Vec::new())
}

/// `$factory->supports($ast, $context)` and `$factory->create($ast,
/// $context)` for a tag line.
pub fn supports_and_create(factory: &dyn PHPStanFactory, input: &str) -> (bool, Box<dyn Tag>) {
    let ast = parse_tag(input);
    let context = global_context();
    let tags = tag_factory();
    let descriptions = DescriptionFactory::new(&tags);
    let supports = factory.supports(&ast, &context);
    let tag = factory
        .create(&ast, &context, &descriptions)
        .unwrap_or_else(|e| panic!("{e:?}"));
    (supports, tag)
}
