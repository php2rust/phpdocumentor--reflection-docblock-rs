//! Port of `Tags\Reference\Reference`, `Reference\Fqsen` and
//! `Reference\Url`: what a `@see` tag refers to.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Reference/Reference.php src/DocBlock/Tags/Reference/Fqsen.php src/DocBlock/Tags/Reference/Url.php

use std::fmt;

use php2rs_compatibility_tools::value::Thrown;

use crate::assert;

/// `Tags\Reference\Reference`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reference {
    /// `Reference\Fqsen`.
    Fqsen(php2rs_phpdocumentor_reflection_common::Fqsen),
    /// `Reference\Url`.
    Url(Url),
}

/// `Reference\Url`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Url {
    uri: String,
}

impl Url {
    /// `new Url($uri)`.
    ///
    /// # Errors
    ///
    /// A `Webmozart\Assert\InvalidArgumentException` for an empty URI.
    pub fn new(uri: &str) -> Result<Self, Thrown> {
        assert::string_not_empty(uri)?;
        Ok(Self {
            uri: uri.to_owned(),
        })
    }
}

impl fmt::Display for Url {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.uri)
    }
}

impl fmt::Display for Reference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fqsen(fqsen) => fqsen.fmt(f),
            Self::Url(url) => url.fmt(f),
        }
    }
}
