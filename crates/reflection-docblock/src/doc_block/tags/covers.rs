//! Port of `Tags\Covers`.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Covers.php

use std::fmt;
use std::sync::LazyLock;

use php2rs_compatibility_tools::regex::Pcre;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_reflection_common::Fqsen;
use php2rs_phpdocumentor_type_resolver::{Context, FqsenResolver};

use crate::assert;
use crate::doc_block::description::Description;
use crate::doc_block::description_factory::DescriptionFactory;
use crate::doc_block::tag::{Tag, tag_boilerplate, text_and_description};
use crate::utils::{pattern, preg_split};

pub(crate) static WHITESPACE: LazyLock<Pcre> = LazyLock::new(|| pattern(r"/\s+/Su"));

/// `Tags\Covers`: `@covers \Fqsen description`.
#[derive(Debug, Clone, PartialEq)]
pub struct Covers {
    refers: Fqsen,
    description: Option<Description>,
}

impl Covers {
    /// `new Covers($refers, $description)`.
    #[must_use]
    pub const fn new(refers: Fqsen, description: Option<Description>) -> Self {
        Self {
            refers,
            description,
        }
    }

    /// `create($body, $descriptionFactory, $resolver, $context)`.
    ///
    /// # Errors
    ///
    /// A `Webmozart\Assert\InvalidArgumentException` for an empty body or a
    /// missing collaborator; the errors of the resolver and the
    /// description factory.
    pub fn create(
        body: &str,
        description_factory: Option<&DescriptionFactory<'_>>,
        resolver: Option<&FqsenResolver>,
        context: Option<&Context>,
    ) -> Result<Self, Thrown> {
        assert::string_not_empty(body)?;
        let description_factory = assert::not_null(description_factory)?;
        let resolver = assert::not_null(resolver)?;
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

/// `resolveFqsen($parts, $fqsenResolver, $context)`: `Class::member`
/// resolves the class and keeps the member. `Covers`, `See` and `Uses`
/// each have a copy of it.
pub(crate) fn resolve_fqsen(
    parts: &str,
    fqsen_resolver: Option<&FqsenResolver>,
    context: Option<&Context>,
) -> Result<Fqsen, Thrown> {
    let fqsen_resolver = assert::not_null(fqsen_resolver)?;
    let mut fqsen_parts = parts.split("::");
    let resolved = fqsen_resolver.resolve(fqsen_parts.next().unwrap_or(""), context)?;
    match fqsen_parts.next() {
        None => Ok(resolved),
        Some(member) => Fqsen::new(&format!("{resolved}::{member}")),
    }
}

impl fmt::Display for Covers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        text_and_description(f, &self.refers.to_string(), self.description.as_ref())
    }
}

impl Tag for Covers {
    fn get_name(&self) -> &'static str {
        "covers"
    }

    fn get_description(&self) -> Option<&Description> {
        self.description.as_ref()
    }

    tag_boilerplate!();
}
