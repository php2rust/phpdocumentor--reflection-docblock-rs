//! Port of `Tags\MethodParameter`.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/MethodParameter.php

use std::fmt;

use php2rs_compatibility_tools::value::Value;
use php2rs_phpdocumentor_type_resolver::Type;

use crate::doc_block::tags::factory::MethodParameterFactory;

/// `MethodParameter::NO_DEFAULT_VALUE`: the default value of a
/// parameter without one.
pub const NO_DEFAULT_VALUE: &str = "__NO_VALUE__";

/// `Tags\MethodParameter`: a parameter of a `@method` tag.
#[derive(Debug, Clone, PartialEq)]
#[expect(clippy::struct_excessive_bools, reason = "upstream's two flags")]
pub struct MethodParameter {
    r#type: Type,
    is_reference: bool,
    is_variadic: bool,
    name: String,
    default_value: Value,
}

impl MethodParameter {
    /// `new MethodParameter($name, $type, $isReference, $isVariadic,
    /// $defaultValue)`; `None` is `NO_DEFAULT_VALUE`.
    #[must_use]
    #[expect(clippy::fn_params_excessive_bools, reason = "upstream's constructor")]
    pub fn new(
        name: &str,
        r#type: Type,
        is_reference: bool,
        is_variadic: bool,
        default_value: Option<Value>,
    ) -> Self {
        Self {
            r#type,
            is_reference,
            is_variadic,
            name: name.to_owned(),
            default_value: default_value.unwrap_or_else(|| Value::from(NO_DEFAULT_VALUE)),
        }
    }

    /// `getName()`.
    #[must_use]
    pub fn get_name(&self) -> &str {
        &self.name
    }

    /// `getType()`.
    #[must_use]
    pub const fn get_type(&self) -> &Type {
        &self.r#type
    }

    /// `isReference()`.
    #[must_use]
    pub const fn is_reference(&self) -> bool {
        self.is_reference
    }

    /// `isVariadic()`.
    #[must_use]
    pub const fn is_variadic(&self) -> bool {
        self.is_variadic
    }

    /// `$defaultValue === self::NO_DEFAULT_VALUE`.
    fn has_default_value(&self) -> bool {
        !self.default_value.identical(&Value::from(NO_DEFAULT_VALUE))
    }

    /// `getDefaultValue()`: the default value as PHP code.
    #[must_use]
    pub fn get_default_value(&self) -> Option<String> {
        self.has_default_value()
            .then(|| MethodParameterFactory.format(&self.default_value))
    }
}

impl fmt::Display for MethodParameter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ", self.r#type)?;
        if self.is_reference {
            f.write_str("&")?;
        }
        if self.is_variadic {
            f.write_str("...")?;
        }
        write!(f, "${}", self.name)?;
        if self.has_default_value() {
            write!(
                f,
                " = {}",
                MethodParameterFactory.format(&self.default_value)
            )?;
        }
        Ok(())
    }
}
