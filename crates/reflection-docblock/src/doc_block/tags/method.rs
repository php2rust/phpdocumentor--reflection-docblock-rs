//! Port of `Tags\Method`.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Method.php

use std::fmt;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_type_resolver::Type;

use crate::assert;
use crate::doc_block::description::Description;
use crate::doc_block::tag::{Tag, render_description, tag_boilerplate};
use crate::doc_block::tags::method_parameter::MethodParameter;
use crate::exception::cannot_create_tag;

/// `Tags\Method`: `@method static Type &name(params) description`.
#[derive(Debug, Clone, PartialEq)]
#[expect(clippy::struct_excessive_bools, reason = "upstream's two flags")]
#[expect(clippy::struct_field_names, reason = "upstream's property name")]
pub struct Method {
    method_name: String,
    is_static: bool,
    return_type: Type,
    returns_reference: bool,
    parameters: Vec<MethodParameter>,
    description: Option<Description>,
}

impl Method {
    /// `new Method($methodName, $parameters, $returnType, $static,
    /// $description, $returnsReference)`. No return type is `void`.
    ///
    /// # Errors
    ///
    /// A `Webmozart\Assert\InvalidArgumentException` for an empty name.
    #[expect(clippy::fn_params_excessive_bools, reason = "upstream's constructor")]
    pub fn new(
        method_name: &str,
        parameters: Vec<MethodParameter>,
        return_type: Option<Type>,
        is_static: bool,
        description: Option<Description>,
        returns_reference: bool,
    ) -> Result<Self, Thrown> {
        assert::string_not_empty(method_name)?;
        Ok(Self {
            method_name: method_name.to_owned(),
            is_static,
            return_type: return_type.unwrap_or(Type::Void),
            returns_reference,
            parameters,
            description,
        })
    }

    /// `create($body)`.
    ///
    /// # Errors
    ///
    /// Always: a `CannotCreateTag`.
    pub fn create(_body: &str) -> Result<Self, Thrown> {
        Err(cannot_create_tag("Method tag cannot be created"))
    }

    /// `getMethodName()`.
    #[must_use]
    pub fn get_method_name(&self) -> &str {
        &self.method_name
    }

    /// `getParameters()`.
    #[must_use]
    pub fn get_parameters(&self) -> &[MethodParameter] {
        &self.parameters
    }

    /// `isStatic()`.
    #[must_use]
    pub const fn is_static(&self) -> bool {
        self.is_static
    }

    /// `getReturnType()`.
    #[must_use]
    pub const fn get_return_type(&self) -> &Type {
        &self.return_type
    }

    /// `returnsReference()`.
    #[must_use]
    pub const fn returns_reference(&self) -> bool {
        self.returns_reference
    }
}

impl fmt::Display for Method {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let arguments: Vec<String> = self.parameters.iter().map(ToString::to_string).collect();
        let description = render_description(self.description.as_ref())?;
        let static_ = if self.is_static { "static" } else { "" };
        let return_type = self.return_type.to_string();
        f.write_str(static_)?;
        if !return_type.is_empty() {
            if !static_.is_empty() {
                f.write_str(" ")?;
            }
            f.write_str(&return_type)?;
        }
        if !self.method_name.is_empty() {
            if !static_.is_empty() || !return_type.is_empty() {
                f.write_str(" ")?;
            }
            if self.returns_reference {
                f.write_str("&")?;
            }
            f.write_str(&self.method_name)?;
        }
        write!(f, "({})", arguments.join(", "))?;
        if !description.is_empty() {
            write!(f, " {description}")?;
        }
        Ok(())
    }
}

impl Tag for Method {
    fn get_name(&self) -> &'static str {
        "method"
    }

    fn get_description(&self) -> Option<&Description> {
        self.description.as_ref()
    }

    tag_boilerplate!();
}
