//! Port of `Tags\Generic`: a tag without a handler of its own.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Generic.php

use std::fmt;
use std::sync::LazyLock;

use php2rs_compatibility_tools::regex::Pcre;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_type_resolver::Context;

use crate::assert;
use crate::doc_block::description::Description;
use crate::doc_block::description_factory::DescriptionFactory;
use crate::doc_block::standard_tag_factory::REGEX_TAGNAME;
use crate::doc_block::tag::{Tag, render_description, tag_boilerplate};
use crate::exception::invalid_argument;
use crate::utils::pattern;

static TAG_NAME: LazyLock<Pcre> = LazyLock::new(|| pattern(&format!("/^{REGEX_TAGNAME}$/u")));

/// `Tags\Generic`: a tag without a handler of its own.
#[derive(Debug, Clone, PartialEq)]
pub struct Generic {
    name: String,
    description: Option<Description>,
}

impl Generic {
    /// `new Generic($name, $description)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` for a name that is not a tag name.
    pub fn new(name: &str, description: Option<Description>) -> Result<Self, Thrown> {
        if !TAG_NAME.is_match(name.as_bytes()).unwrap_or(false) {
            return Err(invalid_argument(format!(
                "The tag name \"{name}\" is not wellformed. Tags may only consist of letters, underscores, hyphens and backslashes."
            )));
        }
        Ok(Self {
            name: name.to_owned(),
            description,
        })
    }

    /// `create($body, $name, $descriptionFactory, $context)`.
    ///
    /// # Errors
    ///
    /// A `Webmozart\Assert\InvalidArgumentException` for an empty name or
    /// without a description factory; the errors of [`Generic::new()`]
    /// and the description factory.
    pub fn create(
        body: &str,
        name: &str,
        description_factory: Option<&DescriptionFactory<'_>>,
        context: Option<&Context>,
    ) -> Result<Self, Thrown> {
        assert::string_not_empty(name)?;
        let description_factory = assert::not_null(description_factory)?;
        let description = if body.is_empty() {
            None
        } else {
            Some(description_factory.create(body, context)?)
        };
        Self::new(name, description)
    }
}

impl fmt::Display for Generic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&render_description(self.description.as_ref())?)
    }
}

impl Tag for Generic {
    fn get_name(&self) -> &str {
        &self.name
    }

    fn get_description(&self) -> Option<&Description> {
        self.description.as_ref()
    }

    tag_boilerplate!();
}
