//! Port of `Tags\Link`.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Link.php

use std::fmt;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_type_resolver::Context;

use crate::assert;
use crate::doc_block::description::Description;
use crate::doc_block::description_factory::DescriptionFactory;
use crate::doc_block::tag::{Tag, tag_boilerplate, text_and_description};
use crate::doc_block::tags::covers::WHITESPACE;
use crate::utils::preg_split;

/// `Tags\Link`: `@link url description`.
#[derive(Debug, Clone, PartialEq)]
pub struct Link {
    link: String,
    description: Option<Description>,
}

impl Link {
    /// `new Link($link, $description)`.
    #[must_use]
    pub fn new(link: &str, description: Option<Description>) -> Self {
        Self {
            link: link.to_owned(),
            description,
        }
    }

    /// `create($body, $descriptionFactory, $context)`.
    ///
    /// # Errors
    ///
    /// A `Webmozart\Assert\InvalidArgumentException` without a description
    /// factory; the errors of the description factory.
    pub fn create(
        body: &str,
        description_factory: Option<&DescriptionFactory<'_>>,
        context: Option<&Context>,
    ) -> Result<Self, Thrown> {
        let description_factory = assert::not_null(description_factory)?;
        let parts = preg_split(&WHITESPACE, body, 2, false)?;
        let description = match parts.get(1) {
            Some(text) => Some(description_factory.create(text, context)?),
            None => None,
        };
        Ok(Self::new(&parts[0], description))
    }

    /// `getLink()`.
    #[must_use]
    pub fn get_link(&self) -> &str {
        &self.link
    }
}

impl fmt::Display for Link {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        text_and_description(f, &self.link, self.description.as_ref())
    }
}

impl Tag for Link {
    fn get_name(&self) -> &'static str {
        "link"
    }

    fn get_description(&self) -> Option<&Description> {
        self.description.as_ref()
    }

    tag_boilerplate!();
}
