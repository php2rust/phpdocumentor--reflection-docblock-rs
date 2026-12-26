//! Port of the tags made of a type and a description.
//!
//! They are `Return_`, `Throws`, `Extends_`, `Implements_`, `Mixin`,
//! `TemplateCovariant`, `TemplateExtends` and `TemplateImplements`, with
//! the `TagWithType::create()` that they share.
//!
//! In PHP `TemplateExtends` is a subclass of `Extends_` and
//! `TemplateImplements` one of `Implements_`; here they are their own
//! types.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Return_.php src/DocBlock/Tags/Throws.php src/DocBlock/Tags/Extends_.php src/DocBlock/Tags/Implements_.php src/DocBlock/Tags/Mixin.php src/DocBlock/Tags/TemplateCovariant.php src/DocBlock/Tags/TemplateExtends.php src/DocBlock/Tags/TemplateImplements.php

use php2rs_compatibility_tools::value::Thrown;

use crate::exception::cannot_create_tag;

/// `TagWithType::create($body)`: a typed tag is made by its factory
/// only, so this is always the `CannotCreateTag` it throws.
#[must_use]
pub fn create_typed_tag(_body: &str) -> Thrown {
    cannot_create_tag("Typed tag cannot be created")
}

/// A tag type made of a type and a description.
macro_rules! typed_tag {
    ($(#[$doc:meta])* $name:ident, $tag:literal) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq)]
        pub struct $name {
            r#type: ::php2rs_phpdocumentor_type_resolver::Type,
            description: Option<$crate::doc_block::description::Description>,
        }

        impl $name {
            #[doc = concat!("`new ", stringify!($name), "($type, $description)`.")]
            #[must_use]
            pub const fn new(
                r#type: ::php2rs_phpdocumentor_type_resolver::Type,
                description: Option<$crate::doc_block::description::Description>,
            ) -> Self {
                Self { r#type, description }
            }

            /// `create($body)`.
            ///
            /// # Errors
            ///
            /// Always: a `CannotCreateTag`.
            pub fn create(body: &str) -> Result<Self, ::php2rs_compatibility_tools::value::Thrown> {
                Err(create_typed_tag(body))
            }
        }

        impl ::std::fmt::Display for $name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                $crate::doc_block::tag::text_and_description(
                    f,
                    &self.r#type.to_string(),
                    self.description.as_ref(),
                )
            }
        }

        impl $crate::doc_block::tag::Tag for $name {
            fn get_name(&self) -> &str {
                $tag
            }

            fn get_description(&self) -> Option<&$crate::doc_block::description::Description> {
                self.description.as_ref()
            }

            fn as_tag_with_type(&self) -> Option<&dyn $crate::doc_block::tag::TagWithType> {
                Some(self)
            }

            $crate::doc_block::tag::tag_boilerplate!();
        }

        impl $crate::doc_block::tag::TagWithType for $name {
            fn get_type(&self) -> Option<&::php2rs_phpdocumentor_type_resolver::Type> {
                Some(&self.r#type)
            }
        }
    };
}

typed_tag!(
    /// `Tags\Return_`: `@return Type description`.
    Return_,
    "return"
);
typed_tag!(
    /// `Tags\Throws`: `@throws Type description`.
    Throws,
    "throws"
);
typed_tag!(
    /// `Tags\Extends_`: `@extends Type description`.
    Extends_,
    "extends"
);
typed_tag!(
    /// `Tags\Implements_`: `@implements Type description`.
    Implements_,
    "implements"
);
typed_tag!(
    /// `Tags\Mixin`: `@mixin Type description`.
    Mixin,
    "mixin"
);
typed_tag!(
    /// `Tags\TemplateCovariant`: `@template-covariant T description`.
    TemplateCovariant,
    "template-covariant"
);
typed_tag!(
    /// `Tags\TemplateExtends`: `@template-extends Type description`.
    TemplateExtends,
    "template-extends"
);
typed_tag!(
    /// `Tags\TemplateImplements`: `@template-implements Type description`.
    TemplateImplements,
    "template-implements"
);
