//! Port of `Tags\Param`.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Param.php

use std::fmt;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_type_resolver::Type;

use crate::doc_block::description::Description;
use crate::doc_block::tag::{Tag, TagWithType, render_description, tag_boilerplate};
use crate::doc_block::tags::typed::create_typed_tag;

/// `Tags\Param`: `@param Type &...$name description`.
#[derive(Debug, Clone, PartialEq)]
#[expect(clippy::struct_excessive_bools, reason = "upstream's two flags")]
pub struct Param {
    variable_name: Option<String>,
    r#type: Option<Type>,
    is_variadic: bool,
    description: Option<Description>,
    is_reference: bool,
}

impl Param {
    /// `new Param($variableName, $type, $isVariadic, $description,
    /// $isReference)`.
    #[must_use]
    #[expect(clippy::fn_params_excessive_bools, reason = "upstream's constructor")]
    pub fn new(
        variable_name: Option<&str>,
        r#type: Option<Type>,
        is_variadic: bool,
        description: Option<Description>,
        is_reference: bool,
    ) -> Self {
        Self {
            variable_name: variable_name.map(str::to_owned),
            r#type,
            is_variadic,
            description,
            is_reference,
        }
    }

    /// `create($body)`.
    ///
    /// # Errors
    ///
    /// Always: a `CannotCreateTag`.
    pub fn create(body: &str) -> Result<Self, Thrown> {
        Err(create_typed_tag(body))
    }

    /// `getVariableName()`.
    #[must_use]
    pub fn get_variable_name(&self) -> Option<&str> {
        self.variable_name.as_deref()
    }

    /// `isVariadic()`.
    #[must_use]
    pub const fn is_variadic(&self) -> bool {
        self.is_variadic
    }

    /// `isReference()`.
    #[must_use]
    pub const fn is_reference(&self) -> bool {
        self.is_reference
    }
}

impl fmt::Display for Param {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let description = render_description(self.description.as_ref())?;
        let mut variable_name = String::new();
        if let Some(name) = self
            .variable_name
            .as_deref()
            .filter(|name| !name.is_empty())
        {
            if self.is_reference {
                variable_name.push('&');
            }
            if self.is_variadic {
                variable_name.push_str("...");
            }
            variable_name.push('$');
            variable_name.push_str(name);
        }
        let r#type = self
            .r#type
            .as_ref()
            .map_or_else(String::new, ToString::to_string);
        let parts = [r#type, variable_name, description];
        let parts: Vec<&str> = parts
            .iter()
            .map(String::as_str)
            .filter(|part| !part.is_empty())
            .collect();
        f.write_str(&parts.join(" "))
    }
}

impl Tag for Param {
    fn get_name(&self) -> &'static str {
        "param"
    }

    fn get_description(&self) -> Option<&Description> {
        self.description.as_ref()
    }

    fn as_tag_with_type(&self) -> Option<&dyn TagWithType> {
        Some(self)
    }

    tag_boilerplate!();
}

impl TagWithType for Param {
    fn get_type(&self) -> Option<&Type> {
        self.r#type.as_ref()
    }
}
