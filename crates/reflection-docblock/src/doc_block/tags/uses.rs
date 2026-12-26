//! Port of `Tags\Uses`.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Uses.php

use std::fmt;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_reflection_common::Fqsen;
use php2rs_phpdocumentor_type_resolver::{Context, FqsenResolver};

use crate::assert;
use crate::doc_block::description::Description;
use crate::doc_block::description_factory::DescriptionFactory;
use crate::doc_block::tag::{Tag, tag_boilerplate, text_and_description};
use crate::doc_block::tags::covers::{WHITESPACE, resolve_fqsen};
use crate::utils::preg_split;

/// `Tags\Uses`: `@uses \Fqsen description`.
#[derive(Debug, Clone, PartialEq)]
pub struct Uses {
    refers: Fqsen,
    description: Option<Description>,
}

impl Uses {
    /// `new Uses($refers, $description)`.
    #[must_use]
    pub const fn new(refers: Fqsen, description: Option<Description>) -> Self {
        Self {
            refers,
            description,
        }
    }

    /// `create($body, $resolver, $descriptionFactory, $context)`.
    ///
    /// # Errors
    ///
    /// A `Webmozart\Assert\InvalidArgumentException` for a missing
    /// collaborator; the errors of the resolver and the description
    /// factory.
    pub fn create(
        body: &str,
        resolver: Option<&FqsenResolver>,
        description_factory: Option<&DescriptionFactory<'_>>,
        context: Option<&Context>,
    ) -> Result<Self, Thrown> {
        let resolver = assert::not_null(resolver)?;
        let description_factory = assert::not_null(description_factory)?;
        let parts = preg_split(&WHITESPACE, body, 2, false)?;
        Ok(Self::new(
            resolve_fqsen(&parts[0], Some(resolver), context)?,
            Some(description_factory.create(parts.get(1).map_or("", String::as_str), context)?),
        ))
    }

    /// `getReference()`.
    #[must_use]
    pub const fn get_reference(&self) -> &Fqsen {
        &self.refers
    }
}

impl fmt::Display for Uses {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        text_and_description(f, &self.refers.to_string(), self.description.as_ref())
    }
}

impl Tag for Uses {
    fn get_name(&self) -> &'static str {
        "uses"
    }

    fn get_description(&self) -> Option<&Description> {
        self.description.as_ref()
    }

    tag_boilerplate!();
}
