//! Port of `Tags\Factory\TemplateFactory` and
//! `Tags\Factory\TemplateCovariantFactory`.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Factory/TemplateFactory.php src/DocBlock/Tags/Factory/TemplateCovariantFactory.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_type_resolver::{Context, TypeResolver};
use php2rs_phpstan_phpdoc_parser::ast::php_doc::{PhpDocTagNode, PhpDocTagValueNode};
use php2rs_phpstan_phpdoc_parser::ast::types::{IdentifierTypeNode, TypeNode};

use crate::doc_block::description_factory::DescriptionFactory;
use crate::doc_block::tag::Tag;
use crate::doc_block::tags::factory::{PHPStanFactory, description_of, wrong_node};
use crate::doc_block::tags::{Template, TemplateCovariant};

/// `Tags\Factory\TemplateFactory`.
#[derive(Debug, Clone)]
pub struct TemplateFactory {
    type_resolver: TypeResolver,
}

impl TemplateFactory {
    /// `new TemplateFactory($typeResolver, $descriptionFactory)`.
    #[must_use]
    pub const fn new(type_resolver: TypeResolver) -> Self {
        Self { type_resolver }
    }
}

impl PHPStanFactory for TemplateFactory {
    fn create(
        &self,
        node: &PhpDocTagNode,
        context: &Context,
        descriptions: &DescriptionFactory<'_>,
    ) -> Result<Box<dyn Tag>, Thrown> {
        let PhpDocTagValueNode::Template(value) = &node.value else {
            return Err(wrong_node("TemplateTagValueNode", &node.value));
        };
        Ok(Box::new(Template::new(
            &value.name,
            Some(
                self.type_resolver
                    .create_type(value.bound.as_deref(), context)?,
            ),
            Some(
                self.type_resolver
                    .create_type(value.default.as_deref(), context)?,
            ),
            Some(descriptions.create(
                description_of(&value.attributes, &value.description),
                Some(context),
            )?),
        )))
    }

    fn supports(&self, node: &PhpDocTagNode, _context: &Context) -> bool {
        matches!(node.value, PhpDocTagValueNode::Template(_)) && node.name == "@template"
    }
}

/// `Tags\Factory\TemplateCovariantFactory`.
#[derive(Debug, Clone)]
pub struct TemplateCovariantFactory {
    type_resolver: TypeResolver,
}

impl TemplateCovariantFactory {
    /// `new TemplateCovariantFactory($typeResolver, $descriptionFactory)`.
    #[must_use]
    pub const fn new(type_resolver: TypeResolver) -> Self {
        Self { type_resolver }
    }
}

impl PHPStanFactory for TemplateCovariantFactory {
    fn create(
        &self,
        node: &PhpDocTagNode,
        context: &Context,
        descriptions: &DescriptionFactory<'_>,
    ) -> Result<Box<dyn Tag>, Thrown> {
        let PhpDocTagValueNode::Template(value) = &node.value else {
            return Err(wrong_node("TemplateTagValueNode", &node.value));
        };
        let name = TypeNode::Identifier(IdentifierTypeNode::new(value.name.clone()));
        Ok(Box::new(TemplateCovariant::new(
            self.type_resolver.create_type(Some(&name), context)?,
            Some(descriptions.create(
                description_of(&value.attributes, &value.description),
                Some(context),
            )?),
        )))
    }

    fn supports(&self, node: &PhpDocTagNode, _context: &Context) -> bool {
        matches!(node.value, PhpDocTagValueNode::Template(_)) && node.name == "@template-covariant"
    }
}
