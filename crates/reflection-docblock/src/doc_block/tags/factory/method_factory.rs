//! Port of `Tags\Factory\MethodFactory`.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Factory/MethodFactory.php

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_phpdocumentor_type_resolver::{Context, Type, TypeResolver};
use php2rs_phpstan_phpdoc_parser::ast::php_doc::{PhpDocTagNode, PhpDocTagValueNode};

use crate::doc_block::description_factory::DescriptionFactory;
use crate::doc_block::tag::Tag;
use crate::doc_block::tags::factory::{PHPStanFactory, wrong_node};
use crate::doc_block::tags::{Method, MethodParameter};

/// `Tags\Factory\MethodFactory`.
#[derive(Debug, Clone)]
pub struct MethodFactory {
    type_resolver: TypeResolver,
}

impl MethodFactory {
    /// `new MethodFactory($typeResolver, $descriptionFactory)`.
    #[must_use]
    pub const fn new(type_resolver: TypeResolver) -> Self {
        Self { type_resolver }
    }
}

impl PHPStanFactory for MethodFactory {
    fn create(
        &self,
        node: &PhpDocTagNode,
        context: &Context,
        descriptions: &DescriptionFactory<'_>,
    ) -> Result<Box<dyn Tag>, Thrown> {
        let PhpDocTagValueNode::Method(value) = &node.value else {
            return Err(wrong_node("MethodTagValueNode", &node.value));
        };
        let parameters = value
            .parameters
            .iter()
            .map(|param| {
                Ok(MethodParameter::new(
                    param.parameter_name.trim_matches('$'),
                    match &param.r#type {
                        None => Type::Mixed,
                        Some(ty) => self.type_resolver.create_type(Some(ty), context)?,
                    },
                    param.is_reference,
                    param.is_variadic,
                    // Upstream keeps the default value as its PHP text.
                    param
                        .default_value
                        .as_ref()
                        .map(|default| Value::from(default.to_string())),
                ))
            })
            .collect::<Result<Vec<_>, Thrown>>()?;
        let return_type = match &value.return_type {
            None => Type::Void,
            Some(ty) => self.type_resolver.create_type(Some(ty), context)?,
        };
        Ok(Box::new(Method::new(
            &value.method_name,
            parameters,
            Some(return_type),
            value.is_static,
            Some(descriptions.create(&value.description, Some(context))?),
            false,
        )?))
    }

    fn supports(&self, node: &PhpDocTagNode, _context: &Context) -> bool {
        matches!(node.value, PhpDocTagValueNode::Method(_))
    }
}
