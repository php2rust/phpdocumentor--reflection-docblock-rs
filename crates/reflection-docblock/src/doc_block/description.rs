//! Port of `DocBlock\Description`: a text with inline tags, kept as a
//! `vsprintf()` template (`%1$s` for the first tag) and the tags.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Description.php

use std::fmt;

use php2rs_compatibility_tools::value::Thrown;

use crate::doc_block::tag::Tag;
use crate::doc_block::tags::formatter::{Formatter, PassthroughFormatter};
use crate::php;
use crate::stack::with_room;

/// `DocBlock\Description`: a text with inline tags, kept as a `vsprintf()`
/// template (`%1$s` for the first tag) and the tags.
#[derive(Debug, Clone, PartialEq)]
pub struct Description {
    body_template: String,
    tags: Vec<Box<dyn Tag>>,
}

impl Description {
    /// `new Description($bodyTemplate, $tags)`.
    #[must_use]
    pub fn new(body_template: &str, tags: Vec<Box<dyn Tag>>) -> Self {
        Self {
            body_template: body_template.to_owned(),
            tags,
        }
    }

    /// `getBodyTemplate()`.
    #[must_use]
    pub fn get_body_template(&self) -> &str {
        &self.body_template
    }

    /// `getTags()`.
    #[must_use]
    pub fn get_tags(&self) -> &[Box<dyn Tag>] {
        &self.tags
    }

    /// `render($formatter)`: the template with each tag as
    /// `{@name body}` through the formatter.
    ///
    /// # Errors
    ///
    /// `vsprintf()`'s `ValueError` for a template that refers to a
    /// missing tag.
    pub fn render(&self, formatter: Option<&dyn Formatter>) -> Result<String, Thrown> {
        if self.tags.is_empty() {
            return php::vsprintf(&self.body_template, &[]);
        }
        let formatter = formatter.unwrap_or(&PassthroughFormatter);
        let tags: Vec<String> = self
            .tags
            .iter()
            .map(|tag| with_room(|| format!("{{{}}}", formatter.format(tag.as_ref()))))
            .collect();
        php::vsprintf(&self.body_template, &tags)
    }
}

/// `__toString()`: `render()`. A template that does not render is a
/// formatting error, as PHP's `ValueError` from `__toString()`.
impl fmt::Display for Description {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render(None).map_err(|_| fmt::Error)?)
    }
}
