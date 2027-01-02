//! Port of `Tags\InvalidTag`: a tag whose handler failed, with the
//! error.
//!
//! PHP replaces the arguments in the error's backtrace by short strings
//! (`flattenExceptionBacktrace()`), so that the tag can be serialized.
//! A [`Thrown`] has no backtrace, so there is nothing to flatten.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/InvalidTag.php

use std::fmt;

use php2rs_compatibility_tools::value::Thrown;

use crate::doc_block::tag::{Tag, tag_boilerplate};

/// `Tags\InvalidTag`: a tag whose handler failed, with the error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidTag {
    name: String,
    body: String,
    throwable: Option<Thrown>,
}

impl InvalidTag {
    /// `InvalidTag::create($body, $name)`.
    #[must_use]
    pub fn create(body: &str, name: &str) -> Self {
        Self {
            name: name.to_owned(),
            body: body.to_owned(),
            throwable: None,
        }
    }

    /// `withError($exception)`: a copy of the tag with the error.
    #[must_use]
    pub fn with_error(&self, exception: Thrown) -> Self {
        Self {
            name: self.name.clone(),
            body: self.body.clone(),
            throwable: Some(exception),
        }
    }

    /// `getException()`.
    #[must_use]
    pub const fn get_exception(&self) -> Option<&Thrown> {
        self.throwable.as_ref()
    }
}

impl fmt::Display for InvalidTag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.body)
    }
}

impl Tag for InvalidTag {
    fn get_name(&self) -> &str {
        &self.name
    }

    tag_boilerplate!();
}
