//! Port of `Tags\Property`, `Tags\PropertyRead` and `Tags\PropertyWrite`
//! (the same class with another name), and of `Tags\Var_`'s twin.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Property.php src/DocBlock/Tags/PropertyRead.php src/DocBlock/Tags/PropertyWrite.php

/// A tag type made of a variable name, a type and a description.
macro_rules! variable_tag {
    ($(#[$doc:meta])* $name:ident, $tag:literal) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq)]
        pub struct $name {
            variable_name: String,
            r#type: Option<::php2rs_phpdocumentor_type_resolver::Type>,
            description: Option<$crate::doc_block::description::Description>,
        }

        impl $name {
            #[doc = concat!("`new ", stringify!($name), "($variableName, $type, $description)`.")]
            #[must_use]
            pub fn new(
                variable_name: &str,
                r#type: Option<::php2rs_phpdocumentor_type_resolver::Type>,
                description: Option<$crate::doc_block::description::Description>,
            ) -> Self {
                Self {
                    variable_name: variable_name.to_owned(),
                    r#type,
                    description,
                }
            }

            /// `getVariableName()`.
            #[must_use]
            pub fn get_variable_name(&self) -> &str {
                &self.variable_name
            }

            /// `create($body)`.
            ///
            /// # Errors
            ///
            /// Always: a `CannotCreateTag`.
            pub fn create(body: &str) -> Result<Self, ::php2rs_compatibility_tools::value::Thrown> {
                Err($crate::doc_block::tags::typed::create_typed_tag(body))
            }
        }

        impl ::std::fmt::Display for $name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                let description =
                    $crate::doc_block::tag::render_description(self.description.as_ref())?;
                let variable_name = if self.variable_name.is_empty() {
                    String::new()
                } else {
                    format!("${}", self.variable_name)
                };
                let r#type = self.r#type.as_ref().map_or_else(String::new, ToString::to_string);
                let parts = [r#type, variable_name, description];
                let parts: Vec<&str> =
                    parts.iter().map(String::as_str).filter(|part| !part.is_empty()).collect();
                f.write_str(&parts.join(" "))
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
                self.r#type.as_ref()
            }
        }
    };
}

pub(crate) use variable_tag;

variable_tag!(
    /// `Tags\Property`: `@property Type $name description`.
    Property,
    "property"
);
variable_tag!(
    /// `Tags\PropertyRead`: `@property-read Type $name description`.
    PropertyRead,
    "property-read"
);
variable_tag!(
    /// `Tags\PropertyWrite`: `@property-write Type $name description`.
    PropertyWrite,
    "property-write"
);
