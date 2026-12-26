//! Port of `Tags\Source`.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Source.php

use std::fmt;
use std::sync::LazyLock;

use php2rs_compatibility_tools::regex::Pcre;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_type_resolver::Context;

use crate::assert;
use crate::doc_block::description::Description;
use crate::doc_block::description_factory::DescriptionFactory;
use crate::doc_block::tag::{Tag, render_description, tag_boilerplate};
use crate::utils::{captures, pattern};

// Upstream's `((?1))` repeats group 1 (`[1-9]\d*`); php-pcre has no
// recursion, so the group is written out.
static LINES: LazyLock<Pcre> =
    LazyLock::new(|| pattern(r"/^([1-9]\d*)\s*(?:([1-9]\d*)\s+)?(.*)$/sux"));

/// `Tags\Source`: `@source starting-line [line-count] [description]`.
/// PHP's constructor takes integer-like values; here they are integers.
#[derive(Debug, Clone, PartialEq)]
pub struct Source {
    starting_line: i64,
    line_count: Option<i64>,
    description: Option<Description>,
}

impl Source {
    /// `new Source($startingLine, $lineCount, $description)`.
    #[must_use]
    pub const fn new(
        starting_line: i64,
        line_count: Option<i64>,
        description: Option<Description>,
    ) -> Self {
        Self {
            starting_line,
            line_count,
            description,
        }
    }

    /// `create($body, $descriptionFactory, $context)`.
    ///
    /// # Errors
    ///
    /// A `Webmozart\Assert\InvalidArgumentException` for an empty body or
    /// without a description factory; the errors of the description
    /// factory.
    pub fn create(
        body: &str,
        description_factory: Option<&DescriptionFactory<'_>>,
        context: Option<&Context>,
    ) -> Result<Self, Thrown> {
        assert::string_not_empty(body)?;
        let description_factory = assert::not_null(description_factory)?;
        let (starting_line, line_count, description) =
            captures(&LINES, body).map_or((1, None, ""), |matches| {
                (
                    int(matches.get(1).copied().flatten()),
                    matches
                        .get(2)
                        .copied()
                        .flatten()
                        .filter(|count| !count.is_empty())
                        .map(|count| int(Some(count))),
                    matches.get(3).copied().flatten().unwrap_or(""),
                )
            });
        Ok(Self::new(
            starting_line,
            line_count,
            Some(description_factory.create(description, context)?),
        ))
    }

    /// `getStartingLine()`.
    #[must_use]
    pub const fn get_starting_line(&self) -> i64 {
        self.starting_line
    }

    /// `getLineCount()`.
    #[must_use]
    pub const fn get_line_count(&self) -> Option<i64> {
        self.line_count
    }
}

/// `(int) $digits` for the digits the patterns match: PHP saturates a
/// number too large for an int.
pub(crate) fn int(digits: Option<&str>) -> i64 {
    digits.map_or(0, |digits| digits.parse().unwrap_or(i64::MAX))
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let description = render_description(self.description.as_ref())?;
        write!(f, "{}", self.starting_line)?;
        if let Some(count) = self.line_count {
            write!(f, " {count}")?;
        }
        if !description.is_empty() {
            write!(f, " {description}")?;
        }
        Ok(())
    }
}

impl Tag for Source {
    fn get_name(&self) -> &'static str {
        "source"
    }

    fn get_description(&self) -> Option<&Description> {
        self.description.as_ref()
    }

    tag_boilerplate!();
}
