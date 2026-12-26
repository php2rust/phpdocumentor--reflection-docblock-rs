//! Port of `Tags\See`.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/See.php

use std::fmt;
use std::sync::LazyLock;

use php2rs_compatibility_tools::regex::Pcre;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_type_resolver::{Context, FqsenResolver};

use crate::assert;
use crate::doc_block::description::Description;
use crate::doc_block::description_factory::DescriptionFactory;
use crate::doc_block::tag::{Tag, tag_boilerplate, text_and_description};
use crate::doc_block::tags::covers::{WHITESPACE, resolve_fqsen};
use crate::doc_block::tags::reference::{Reference, Url};
use crate::utils::{pattern, preg_split};

static URL: LazyLock<Pcre> = LazyLock::new(|| pattern(r"#\w://\w#"));

/// `Tags\See`: `@see \Fqsen` or `@see url`, then a description.
#[derive(Debug, Clone, PartialEq)]
pub struct See {
    refers: Reference,
    description: Option<Description>,
}

impl See {
    /// `new See($refers, $description)`.
    #[must_use]
    pub const fn new(refers: Reference, description: Option<Description>) -> Self {
        Self {
            refers,
            description,
        }
    }

    /// `create($body, $typeResolver, $descriptionFactory, $context)`.
    ///
    /// # Errors
    ///
    /// A `Webmozart\Assert\InvalidArgumentException` for a missing
    /// collaborator; the errors of the resolver and the description
    /// factory.
    pub fn create(
        body: &str,
        type_resolver: Option<&FqsenResolver>,
        description_factory: Option<&DescriptionFactory<'_>>,
        context: Option<&Context>,
    ) -> Result<Self, Thrown> {
        let description_factory = assert::not_null(description_factory)?;
        let parts = preg_split(&WHITESPACE, body, 2, false)?;
        let description = match parts.get(1) {
            Some(text) => Some(description_factory.create(text, context)?),
            None => None,
        };
        // https://tools.ietf.org/html/rfc2396#section-3
        if URL.is_match(parts[0].as_bytes()).unwrap_or(false) {
            return Ok(Self::new(Reference::Url(Url::new(&parts[0])?), description));
        }
        Ok(Self::new(
            Reference::Fqsen(resolve_fqsen(&parts[0], type_resolver, context)?),
            description,
        ))
    }

    /// `getReference()`.
    #[must_use]
    pub const fn get_reference(&self) -> &Reference {
        &self.refers
    }
}

impl fmt::Display for See {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        text_and_description(f, &self.refers.to_string(), self.description.as_ref())
    }
}

impl Tag for See {
    fn get_name(&self) -> &'static str {
        "see"
    }

    fn get_description(&self) -> Option<&Description> {
        self.description.as_ref()
    }

    tag_boilerplate!();
}
