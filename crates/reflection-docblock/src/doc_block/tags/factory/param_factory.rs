//! Port of `Tags\Factory\ParamFactory`.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Factory/ParamFactory.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_type_resolver::{Context, TypeResolver};
use php2rs_phpstan_phpdoc_parser::ast::php_doc::{PhpDocTagNode, PhpDocTagValueNode};
use php2rs_phpstan_phpdoc_parser::ast::types::{IdentifierTypeNode, TypeNode};

use crate::doc_block::description_factory::DescriptionFactory;
use crate::doc_block::tag::Tag;
use crate::doc_block::tags::factory::{PHPStanFactory, description_of};
use crate::doc_block::tags::{InvalidTag, Param};
use crate::exception::{ASSERT_EXCEPTION, parser_exception_from};

/// `Tags\Factory\ParamFactory`.
#[derive(Debug, Clone)]
pub struct ParamFactory {
    type_resolver: TypeResolver,
}

impl ParamFactory {
    /// `new ParamFactory($typeResolver, $descriptionFactory)`.
    #[must_use]
    pub const fn new(type_resolver: TypeResolver) -> Self {
        Self { type_resolver }
    }
}

impl PHPStanFactory for ParamFactory {
    fn create(
        &self,
        node: &PhpDocTagNode,
        context: &Context,
        descriptions: &DescriptionFactory<'_>,
    ) -> Result<Box<dyn Tag>, Thrown> {
        let (r#type, is_variadic, is_reference, parameter_name, description, attributes) =
            match &node.value {
                PhpDocTagValueNode::Invalid(value) => {
                    return Ok(Box::new(
                        InvalidTag::create(&value.value, "param")
                            .with_error(parser_exception_from(&value.exception())),
                    ));
                }
                PhpDocTagValueNode::Param(value) => (
                    Some(&value.r#type),
                    value.is_variadic,
                    value.is_reference,
                    &value.parameter_name,
                    &value.description,
                    &value.attributes,
                ),
                PhpDocTagValueNode::TypelessParam(value) => (
                    None,
                    value.is_variadic,
                    value.is_reference,
                    &value.parameter_name,
                    &value.description,
                    &value.attributes,
                ),
                other => {
                    return Err(Thrown::new(
                        ASSERT_EXCEPTION,
                        format!(
                            "Expected an instance of any of \"{ns}ParamTagValueNode\", \"{ns}TypelessParamTagValueNode\". Got: {ns}{}",
                            other.class_name(),
                            ns = "PHPStan\\PhpDocParser\\Ast\\PhpDoc\\",
                        ),
                        0,
                    ));
                }
            };
        if matches!(r#type, Some(TypeNode::OffsetAccess(_))) {
            return Ok(Box::new(InvalidTag::create(
                &node.value.to_string(),
                "param",
            )));
        }
        let mixed = TypeNode::Identifier(IdentifierTypeNode::new("mixed"));
        Ok(Box::new(Param::new(
            Some(parameter_name.trim_matches('$')),
            Some(
                self.type_resolver
                    .create_type(Some(r#type.unwrap_or(&mixed)), context)?,
            ),
            is_variadic,
            Some(descriptions.create(description_of(attributes, description), Some(context))?),
            is_reference,
        )))
    }

    fn supports(&self, node: &PhpDocTagNode, _context: &Context) -> bool {
        matches!(
            node.value,
            PhpDocTagValueNode::Param(_) | PhpDocTagValueNode::TypelessParam(_)
        ) || node.name == "@param"
    }
}
