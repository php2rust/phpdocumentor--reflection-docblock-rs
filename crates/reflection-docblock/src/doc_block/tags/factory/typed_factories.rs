//! Port of the factories of the tags made of a type, maybe a name, and a
//! description.
//!
//! They are `ExtendsFactory`, `ImplementsFactory`, `MixinFactory`,
//! `ReturnFactory`, `ThrowsFactory`, `PropertyFactory`,
//! `PropertyReadFactory`, `PropertyWriteFactory` and `VarFactory`.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Factory/ExtendsFactory.php src/DocBlock/Tags/Factory/ImplementsFactory.php src/DocBlock/Tags/Factory/MixinFactory.php src/DocBlock/Tags/Factory/ReturnFactory.php src/DocBlock/Tags/Factory/ThrowsFactory.php src/DocBlock/Tags/Factory/PropertyFactory.php src/DocBlock/Tags/Factory/PropertyReadFactory.php src/DocBlock/Tags/Factory/PropertyWriteFactory.php src/DocBlock/Tags/Factory/VarFactory.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_type_resolver::{Context, TypeResolver};
use php2rs_phpstan_phpdoc_parser::ast::php_doc::{PhpDocTagNode, PhpDocTagValueNode};
use php2rs_phpstan_phpdoc_parser::ast::types::TypeNode;

use crate::doc_block::description_factory::DescriptionFactory;
use crate::doc_block::tag::Tag;
use crate::doc_block::tags::factory::{PHPStanFactory, description_of, wrong_node};
use crate::doc_block::tags::{
    Extends_, Implements_, Mixin, Property, PropertyRead, PropertyWrite, Return_, Throws, Var_,
};

/// A factory of a tag made of the node's type and description.
/// `$type_node` turns the node's `type` into a `&TypeNode` (an owned one
/// for the `GenericTypeNode` of `@extends`).
macro_rules! type_factory {
    (
        $(#[$doc:meta])* $name:ident, $variant:ident, $class:literal, $tag:ident,
        name: $tag_name:expr, type: |$value:ident| $type_node:expr
    ) => {
        $(#[$doc])*
        #[derive(Debug, Clone)]
        pub struct $name {
            type_resolver: TypeResolver,
        }

        impl $name {
            #[doc = concat!("`new ", stringify!($name), "($typeResolver, $descriptionFactory)`.")]
            #[must_use]
            pub const fn new(type_resolver: TypeResolver) -> Self {
                Self { type_resolver }
            }
        }

        impl PHPStanFactory for $name {
            fn create(
                &self,
                node: &PhpDocTagNode,
                context: &Context,
                descriptions: &DescriptionFactory<'_>,
            ) -> Result<Box<dyn Tag>, Thrown> {
                let PhpDocTagValueNode::$variant($value) = &node.value else {
                    return Err(wrong_node($class, &node.value));
                };
                let type_node: TypeNode = $type_node;
                Ok(Box::new($tag::new(
                    self.type_resolver.create_type(Some(&type_node), context)?,
                    Some(descriptions.create(
                        description_of(&$value.attributes, &$value.description),
                        Some(context),
                    )?),
                )))
            }

            fn supports(&self, node: &PhpDocTagNode, _context: &Context) -> bool {
                let name: Option<&str> = $tag_name;
                matches!(node.value, PhpDocTagValueNode::$variant(_))
                    && name.is_none_or(|name| node.name == name)
            }
        }
    };
}

type_factory!(
    /// `Tags\Factory\ExtendsFactory`.
    ExtendsFactory, Extends, "ExtendsTagValueNode", Extends_,
    name: Some("@extends"), type: |value| TypeNode::Generic(value.r#type.clone())
);
type_factory!(
    /// `Tags\Factory\ImplementsFactory`.
    ImplementsFactory, Implements, "ImplementsTagValueNode", Implements_,
    name: Some("@implements"), type: |value| TypeNode::Generic(value.r#type.clone())
);
type_factory!(
    /// `Tags\Factory\MixinFactory`.
    MixinFactory, Mixin, "MixinTagValueNode", Mixin,
    name: None, type: |value| value.r#type.clone()
);
type_factory!(
    /// `Tags\Factory\ReturnFactory`.
    ReturnFactory, Return, "ReturnTagValueNode", Return_,
    name: None, type: |value| value.r#type.clone()
);
type_factory!(
    /// `Tags\Factory\ThrowsFactory`.
    ThrowsFactory, Throws, "ThrowsTagValueNode", Throws,
    name: None, type: |value| value.r#type.clone()
);

/// A factory of a tag made of the node's variable name, type and
/// description.
macro_rules! variable_factory {
    (
        $(#[$doc:meta])* $name:ident, $variant:ident, $class:literal, $tag:ident,
        name: $tag_name:expr, field: $field:ident
    ) => {
        $(#[$doc])*
        #[derive(Debug, Clone)]
        pub struct $name {
            type_resolver: TypeResolver,
        }

        impl $name {
            #[doc = concat!("`new ", stringify!($name), "($typeResolver, $descriptionFactory)`.")]
            #[must_use]
            pub const fn new(type_resolver: TypeResolver) -> Self {
                Self { type_resolver }
            }
        }

        impl PHPStanFactory for $name {
            fn create(
                &self,
                node: &PhpDocTagNode,
                context: &Context,
                descriptions: &DescriptionFactory<'_>,
            ) -> Result<Box<dyn Tag>, Thrown> {
                let PhpDocTagValueNode::$variant(value) = &node.value else {
                    return Err(wrong_node($class, &node.value));
                };
                Ok(Box::new($tag::new(
                    value.$field.trim_matches('$'),
                    Some(self.type_resolver.create_type(Some(&value.r#type), context)?),
                    Some(descriptions.create(
                        description_of(&value.attributes, &value.description),
                        Some(context),
                    )?),
                )))
            }

            fn supports(&self, node: &PhpDocTagNode, _context: &Context) -> bool {
                let name: Option<&str> = $tag_name;
                matches!(node.value, PhpDocTagValueNode::$variant(_))
                    && name.is_none_or(|name| node.name == name)
            }
        }
    };
}

variable_factory!(
    /// `Tags\Factory\PropertyFactory`.
    PropertyFactory, Property, "PropertyTagValueNode", Property,
    name: Some("@property"), field: property_name
);
variable_factory!(
    /// `Tags\Factory\PropertyReadFactory`.
    PropertyReadFactory, Property, "PropertyTagValueNode", PropertyRead,
    name: Some("@property-read"), field: property_name
);
variable_factory!(
    /// `Tags\Factory\PropertyWriteFactory`.
    PropertyWriteFactory, Property, "PropertyTagValueNode", PropertyWrite,
    name: Some("@property-write"), field: property_name
);
variable_factory!(
    /// `Tags\Factory\VarFactory`.
    VarFactory, Var, "VarTagValueNode", Var_,
    name: None, field: variable_name
);
