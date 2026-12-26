//! Port of `Tags\Example`.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Example.php

use std::fmt;
use std::sync::LazyLock;

use php2rs_compatibility_tools::regex::Pcre;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_compatibility_tools::value::url::rawurlencode;

use crate::assert;
use crate::doc_block::tag::{Tag, tag_boilerplate};
use crate::doc_block::tags::source::int;
use crate::utils::{captures, pattern, trim};

static FILE: LazyLock<Pcre> =
    LazyLock::new(|| pattern(r#"/^\s*(?:(\"[^\"]+\")|(\S+))(?:\s+(.*))?$/sux"#));
// Upstream's `((?1))` repeats group 1 (`[1-9]\d*`); php-pcre has no
// recursion, so the group is written out.
static LINES: LazyLock<Pcre> =
    LazyLock::new(|| pattern(r"/^([1-9]\d*)(?:\s+([1-9]\d*)\s*)?(.*)$/sux"));

/// `Tags\Example`: `@example path [starting-line [line-count]] [text]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Example {
    file_path: String,
    is_uri: bool,
    starting_line: i64,
    line_count: i64,
    content: Option<String>,
}

impl Example {
    /// `new Example($filePath, $isURI, $startingLine, $lineCount, $content)`.
    ///
    /// # Errors
    ///
    /// A `Webmozart\Assert\InvalidArgumentException` for an empty path, a
    /// starting line below 1 or a negative line count.
    pub fn new(
        file_path: &str,
        is_uri: bool,
        starting_line: i64,
        line_count: i64,
        content: Option<&str>,
    ) -> Result<Self, Thrown> {
        assert::string_not_empty(file_path)?;
        assert::greater_than_eq(starting_line, 1)?;
        assert::greater_than_eq(line_count, 0)?;
        Ok(Self {
            file_path: file_path.to_owned(),
            is_uri,
            starting_line,
            line_count,
            content: content.map(|content| trim(content).to_owned()),
        })
    }

    /// `getContent()`: the content, or else the file path (URL-encoded
    /// for a relative URI).
    #[must_use]
    pub fn get_content(&self) -> String {
        match self.content.as_deref() {
            Some(content) if !content.is_empty() => content.to_owned(),
            _ => {
                if self.is_uri && !self.file_path.contains(':') {
                    let encoded = String::from_utf8_lossy(&rawurlencode(self.file_path.as_bytes()))
                        .replace("%2F", "/");
                    return trim(&encoded).to_owned();
                }
                trim(&self.file_path).to_owned()
            }
        }
    }

    /// `getDescription()`: the content. (Unlike other tags, an example's
    /// description is a string.)
    #[must_use]
    pub fn get_description(&self) -> Option<&str> {
        self.content.as_deref()
    }

    /// `create($body)`: `None` for an empty body.
    ///
    /// # Errors
    ///
    /// As [`Example::new()`].
    pub fn create(body: &str) -> Result<Option<Self>, Thrown> {
        let Some(matches) = captures(&FILE, body) else {
            return Ok(None);
        };
        let mut file_path = None;
        let mut file_uri = None;
        match matches
            .get(1)
            .copied()
            .flatten()
            .filter(|path| !path.is_empty())
        {
            Some(path) => file_path = Some(path),
            None => file_uri = Some(matches.get(2).copied().flatten().unwrap_or("")),
        }
        let mut starting_line = 1;
        let mut line_count = 0;
        let mut description = None;
        if let Some(text) = matches.get(3).copied().flatten() {
            description = Some(text);
            if let Some(content) = captures(&LINES, text) {
                starting_line = int(content.get(1).copied().flatten());
                if let Some(count) = content.get(2).copied().flatten() {
                    line_count = int(Some(count));
                }
                if let Some(rest) = content.get(3).copied().flatten() {
                    description = Some(rest);
                }
            }
        }
        Self::new(
            file_path.or(file_uri).unwrap_or(""),
            file_uri.is_some(),
            starting_line,
            line_count,
            description,
        )
        .map(Some)
    }

    /// `getFilePath()`: the path without its quotes.
    #[must_use]
    pub fn get_file_path(&self) -> &str {
        self.file_path.trim_matches('"')
    }

    /// `getStartingLine()`.
    #[must_use]
    pub const fn get_starting_line(&self) -> i64 {
        self.starting_line
    }

    /// `getLineCount()`.
    #[must_use]
    pub const fn get_line_count(&self) -> i64 {
        self.line_count
    }
}

impl fmt::Display for Example {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let is_default_line = self.starting_line == 1 && self.line_count == 0;
        let mut parts = vec![self.file_path.clone()];
        if !is_default_line {
            parts.push(self.starting_line.to_string());
            parts.push(self.line_count.to_string());
        }
        parts.push(self.content.clone().unwrap_or_default());
        let parts: Vec<String> = parts.into_iter().filter(|part| !part.is_empty()).collect();
        f.write_str(&parts.join(" "))
    }
}

impl Tag for Example {
    fn get_name(&self) -> &'static str {
        "example"
    }

    tag_boilerplate!();
}
