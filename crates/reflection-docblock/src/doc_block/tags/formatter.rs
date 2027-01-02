//! Port of `Tags\Formatter` and its two formatters.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Formatter.php src/DocBlock/Tags/Formatter/AlignFormatter.php src/DocBlock/Tags/Formatter/PassthroughFormatter.php

use crate::doc_block::tag::Tag;

/// `Tags\Formatter`: how a tag is written as text.
pub trait Formatter {
    /// `format($tag)`.
    fn format(&self, tag: &dyn Tag) -> String;
}

/// `Formatter\PassthroughFormatter`: `@name body`.
#[derive(Debug, Clone, Copy, Default)]
pub struct PassthroughFormatter;

impl Formatter for PassthroughFormatter {
    fn format(&self, tag: &dyn Tag) -> String {
        format!("@{} {tag}", tag.get_name())
            .trim_matches([' ', '\t', '\n', '\r', '\0', '\x0B'])
            .to_owned()
    }
}

/// `Formatter\AlignFormatter`: the bodies of the tags aligned after the
/// longest tag name.
#[derive(Debug, Clone, Copy, Default)]
pub struct AlignFormatter {
    max_len: usize,
}

impl AlignFormatter {
    /// `new AlignFormatter($tags)`.
    #[must_use]
    pub fn new(tags: &[Box<dyn Tag>]) -> Self {
        Self {
            max_len: tags
                .iter()
                .map(|tag| tag.get_name().len())
                .max()
                .unwrap_or(0),
        }
    }
}

impl Formatter for AlignFormatter {
    fn format(&self, tag: &dyn Tag) -> String {
        let name = tag.get_name();
        // PHP's str_repeat() refuses a negative count.
        let padding = (self.max_len + 1).saturating_sub(name.len());
        format!("@{name}{}{tag}", " ".repeat(padding))
    }
}
