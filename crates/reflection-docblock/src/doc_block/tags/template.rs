//! Port of `Tags\Template`.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Template.php

use std::fmt;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_type_resolver::Type;

use crate::doc_block::description::Description;
use crate::doc_block::tag::{Tag, render_description, tag_boilerplate};
use crate::exception::cannot_create_tag;

/// `Tags\Template`: `@template T of Bound = Default description`.
#[derive(Debug, Clone, PartialEq)]
#[expect(clippy::struct_field_names, reason = "upstream's property name")]
pub struct Template {
    template_name: String,
    bound: Option<Type>,
    default: Option<Type>,
    description: Option<Description>,
}

impl Template {
    /// `new Template($templateName, $bound, $default, $description)`.
    #[must_use]
    pub fn new(
        template_name: &str,
        bound: Option<Type>,
        default: Option<Type>,
        description: Option<Description>,
    ) -> Self {
        Self {
            template_name: template_name.to_owned(),
            bound,
            default,
            description,
        }
    }

    /// `create($body)`.
    ///
    /// # Errors
    ///
    /// Always: a `CannotCreateTag`.
    pub fn create(_body: &str) -> Result<Self, Thrown> {
        Err(cannot_create_tag("Template tag cannot be created"))
    }

    /// `getTemplateName()`.
    #[must_use]
    pub fn get_template_name(&self) -> &str {
        &self.template_name
    }

    /// `getBound()`.
    #[must_use]
    pub const fn get_bound(&self) -> Option<&Type> {
        self.bound.as_ref()
    }

    /// `getDefault()`.
    #[must_use]
    pub const fn get_default(&self) -> Option<&Type> {
        self.default.as_ref()
    }
}

impl fmt::Display for Template {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let description = render_description(self.description.as_ref())?;
        f.write_str(&self.template_name)?;
        if let Some(bound) = &self.bound {
            write!(f, " of {bound}")?;
        }
        if let Some(default) = &self.default {
            write!(f, " = {default}")?;
        }
        if !description.is_empty() {
            write!(f, " {description}")?;
        }
        Ok(())
    }
}

impl Tag for Template {
    fn get_name(&self) -> &'static str {
        "template"
    }

    fn get_description(&self) -> Option<&Description> {
        self.description.as_ref()
    }

    tag_boilerplate!();
}
