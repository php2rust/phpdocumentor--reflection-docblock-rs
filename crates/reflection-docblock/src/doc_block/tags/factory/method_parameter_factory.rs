//! Port of `Tags\Factory\MethodParameterFactory`: a default value as PHP
//! code.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Factory/MethodParameterFactory.php

use php2rs_compatibility_tools::value::Value;

use crate::php::{Scalar, var_export};

/// `Tags\Factory\MethodParameterFactory`: a default value as PHP code.
#[derive(Debug, Clone, Copy, Default)]
pub struct MethodParameterFactory;

impl MethodParameterFactory {
    /// `format($defaultValue)`: `var_export()` of a scalar, `null`, an
    /// array of the formatted values, or `new Class()`; `''` for a
    /// resource.
    #[must_use]
    #[expect(clippy::unused_self, reason = "an instance method upstream")]
    pub fn format(self, default_value: &Value) -> String {
        format_value(default_value).unwrap_or_default()
    }
}

/// The `format<Type>()` method for the value's type, if there is one.
fn format_value(value: &Value) -> Option<String> {
    Some(match value {
        Value::Null => "null".to_owned(),
        Value::Bool(value) => var_export(Scalar::Bool(*value)),
        Value::Int(value) => var_export(Scalar::Int(*value)),
        Value::Float(value) => var_export(Scalar::Float(*value)),
        Value::String(value) => var_export(Scalar::String(&value.to_string_lossy())),
        Value::Array(array) => {
            let last = array.last().map(|(key, _)| key.clone());
            let mut formatted = String::from("[");
            for (key, value) in array.iter() {
                let Some(text) = format_value(value) else {
                    continue;
                };
                formatted.push_str(&text);
                if Some(key) == last.as_ref() {
                    continue;
                }
                formatted.push(',');
            }
            formatted.push(']');
            formatted
        }
        Value::Object(object) => format!("new {}()", object.class()),
        Value::Resource(_) => return None,
    })
}
