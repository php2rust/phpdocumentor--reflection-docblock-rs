//! Port of `DocBlock\Serializer`: a `DocBlock` back to a doc comment.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Serializer.php

use std::fmt::Write as _;

use crate::doc_block::DocBlock;
use crate::doc_block::tags::formatter::{Formatter, PassthroughFormatter};
use crate::php::wordwrap;

/// `DocBlock\Serializer`: a `DocBlock` back to a doc comment.
pub struct Serializer {
    indent_string: String,
    indent: usize,
    is_first_line_indented: bool,
    line_length: Option<usize>,
    tag_formatter: Box<dyn Formatter>,
    line_ending: String,
}

impl Default for Serializer {
    fn default() -> Self {
        Self::new(0, " ", true, None, None, "\n")
    }
}

impl Serializer {
    /// `new Serializer($indent, $indentString, $indentFirstLine,
    /// $lineLength, $tagFormatter, $lineEnding)`.
    #[must_use]
    pub fn new(
        indent: usize,
        indent_string: &str,
        indent_first_line: bool,
        line_length: Option<usize>,
        tag_formatter: Option<Box<dyn Formatter>>,
        line_ending: &str,
    ) -> Self {
        Self {
            indent_string: indent_string.to_owned(),
            indent,
            is_first_line_indented: indent_first_line,
            line_length,
            tag_formatter: tag_formatter.unwrap_or_else(|| Box::new(PassthroughFormatter)),
            line_ending: line_ending.to_owned(),
        }
    }

    /// `getDocComment($docblock)`.
    #[must_use]
    pub fn get_doc_comment(&self, docblock: &DocBlock) -> String {
        let indent = self.indent_string.repeat(self.indent);
        let first_indent = if self.is_first_line_indented {
            indent.as_str()
        } else {
            ""
        };
        // 3 === strlen(' * ')
        let wrap_length = self
            .line_length
            .map(|length| length.saturating_sub(indent.len() + 3));
        let text = Self::remove_trailing_spaces(
            &indent,
            &Self::add_asterisks_for_each_line(
                &indent,
                &Self::summary_and_description(docblock, wrap_length),
            ),
        );
        let mut comment = format!("{first_indent}/**\n");
        if !text.is_empty() && text != "0" {
            let _ = write!(comment, "{indent} * {text}\n{indent} *\n");
        }
        let comment = self.add_tag_block(docblock, wrap_length, &indent, comment);
        format!("{comment}{indent} */").replace('\n', &self.line_ending)
    }

    fn remove_trailing_spaces(indent: &str, text: &str) -> String {
        text.replace(&format!("\n{indent} * \n"), &format!("\n{indent} *\n"))
    }

    fn add_asterisks_for_each_line(indent: &str, text: &str) -> String {
        text.replace('\n', &format!("\n{indent} * "))
    }

    fn summary_and_description(docblock: &DocBlock, wrap_length: Option<usize>) -> String {
        let description = docblock.get_description().to_string();
        let mut text = docblock.get_summary().to_owned();
        if !description.is_empty() && description != "0" {
            text.push_str("\n\n");
            text.push_str(&description);
        }
        match wrap_length {
            Some(width) => wordwrap(&text, width),
            None => text,
        }
    }

    fn add_tag_block(
        &self,
        docblock: &DocBlock,
        wrap_length: Option<usize>,
        indent: &str,
        mut comment: String,
    ) -> String {
        for tag in docblock.get_tags() {
            let mut tag_text = self.tag_formatter.format(tag.as_ref());
            if let Some(width) = wrap_length {
                tag_text = wordwrap(&tag_text, width);
            }
            let tag_text = tag_text.replace('\n', &format!("\n{indent} * "));
            let _ = writeln!(comment, "{indent} * {tag_text}");
        }
        comment
    }
}
