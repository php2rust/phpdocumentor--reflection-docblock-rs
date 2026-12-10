//! Port of `DocBlock\DescriptionFactory`: a description text parsed into
//! a [`Description`], its inline tags (`{@link ...}`) made by a tag
//! factory.
//!
//! PHP's pattern for an inline tag matches nested braces with a
//! recursive group (`(?1)`), which php2rust-regex does not translate;
//! [`inline_tag_end()`] matches the same text by hand.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/DescriptionFactory.php

use std::fmt;
use std::sync::LazyLock;

use php_pcre::Pcre;
use php_value::Thrown;
use type_resolver::Context;

use crate::doc_block::description::Description;
use crate::doc_block::tags::factory::Factory;
use crate::utils;

static LINE_BREAK: LazyLock<Pcre> = LazyLock::new(|| utils::pattern("/\r\n?|\n/"));

/// `DescriptionFactory`. PHP keeps the tag factory in the object; it is
/// borrowed here, because the tag factory in turn uses a description
/// factory for the descriptions of its tags.
#[derive(Clone, Copy)]
pub struct DescriptionFactory<'a> {
    tag_factory: &'a dyn Factory,
}

impl<'a> DescriptionFactory<'a> {
    /// `new DescriptionFactory($tagFactory)`.
    #[must_use]
    pub fn new(tag_factory: &'a dyn Factory) -> Self {
        Self { tag_factory }
    }

    /// The tag factory.
    #[must_use]
    pub fn tag_factory(&self) -> &'a dyn Factory {
        self.tag_factory
    }

    /// `create($contents, $context)`.
    ///
    /// # Errors
    ///
    /// The errors of the tag factory for an inline tag.
    pub fn create(&self, contents: &str, context: Option<&Context>) -> Result<Description, Thrown> {
        let mut tokens = lex(contents)?;
        let mut tags = Vec::new();
        for (tag_count, i) in (1..tokens.len()).step_by(2).enumerate() {
            tags.push(self.tag_factory.create(&tokens[i], context)?);
            tokens[i] = format!("%{}$s", tag_count + 1);
        }
        // In order to allow "literal" inline tags, the otherwise invalid
        // sequence "{@}" is changed to "@", and "{}" is changed to "}".
        // "%" is escaped to "%%" because of vsprintf.
        for token in tokens.iter_mut().step_by(2) {
            *token = token
                .replace("{@}", "@")
                .replace("{}", "}")
                .replace('%', "%%");
        }
        Ok(Description::new(&tokens.concat(), tags))
    }
}

impl fmt::Debug for DescriptionFactory<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DescriptionFactory")
    }
}

/// `lex($contents)`: the text split at inline tags; the odd entries are
/// the tags without their braces (`preg_split()` with
/// `PREG_SPLIT_DELIM_CAPTURE`).
fn lex(contents: &str) -> Result<Vec<String>, Thrown> {
    let contents = remove_superfluous_starting_whitespace(contents)?;
    // Performance optimization; if there is no inline tag, don't bother
    // splitting it up.
    if !contents.contains("{@") {
        return Ok(vec![contents]);
    }
    let mut tokens = Vec::new();
    let mut last = 0;
    let mut offset = 0;
    while let Some(found) = contents[offset..].find('{') {
        let start = offset + found;
        match inline_tag_end(&contents, start) {
            Some(end) => {
                tokens.push(contents[last..start].to_owned());
                tokens.push(contents[start + 1..end - 1].to_owned());
                last = end;
                offset = end;
            }
            None => offset = start + 1,
        }
    }
    tokens.push(contents[last..].to_owned());
    Ok(tokens)
}

/// The end (after the `}`) of an inline tag that starts with the `{` at
/// `start`, as PHP's pattern matches it:
///
/// ```text
/// \{ (?!(?:@\}|@\*\}) ) (\@ [^{}]* (?: (?: \{(?1)?\} | \{ ) [^{}]* )* ) \}
/// ```
///
/// The group is greedy and backtracks: a nested `{` takes its matching
/// `}` when it can, else stands alone; the tag ends at the last `}` that
/// lets the whole pattern match.
fn inline_tag_end(contents: &str, start: usize) -> Option<usize> {
    let bytes = contents.as_bytes();
    let rest = &bytes[start + 1..];
    if rest.starts_with(b"@}") || rest.starts_with(b"@*}") || !rest.starts_with(b"@") {
        return None;
    }
    // Every way group 1 can end, starting after the `@`; the pattern then
    // needs a `}` there. The first (greediest) one wins.
    group_ends(bytes, start + 2)
        .into_iter()
        .find(|&end| bytes.get(end) == Some(&b'}'))
        .map(|end| end + 1)
}

/// The positions where `[^{}]* (?: (?: \{(?1)?\} | \{ ) [^{}]* )*` can
/// end when it starts at `pos`, greediest first (PCRE's backtracking
/// order).
fn group_ends(bytes: &[u8], pos: usize) -> Vec<usize> {
    let mut ends = Vec::new();
    let text_end = skip_text(bytes, pos);
    repetitions(bytes, text_end, &mut ends);
    ends
}

/// `[^{}]*`: possessive in effect (no `{` or `}` can follow inside).
const fn skip_text(bytes: &[u8], mut pos: usize) -> usize {
    while pos < bytes.len() && bytes[pos] != b'{' && bytes[pos] != b'}' {
        pos += 1;
    }
    pos
}

/// `(?: (?: \{(?1)?\} | \{ ) [^{}]* )*` from `pos`: the ends of every
/// number of repetitions, most repetitions (and the first alternatives)
/// first; zero repetitions (`pos`) last.
fn repetitions(bytes: &[u8], pos: usize, ends: &mut Vec<usize>) {
    if bytes.get(pos) == Some(&b'{') {
        // `\{(?1)\}` for each way the recursion can end, then `\{\}`, then
        // a lone `\{`.
        let mut after_braces = Vec::new();
        if bytes.get(pos + 1) == Some(&b'@') {
            for end in group_ends(bytes, pos + 2) {
                if bytes.get(end) == Some(&b'}') {
                    after_braces.push(end + 1);
                }
            }
        }
        if bytes.get(pos + 1) == Some(&b'}') {
            after_braces.push(pos + 2);
        }
        after_braces.push(pos + 1);
        for after in after_braces {
            let text_end = skip_text(bytes, after);
            repetitions(bytes, text_end, ends);
        }
    }
    ends.push(pos);
}

/// `removeSuperfluousStartingWhitespace($contents)`: the common
/// indentation of the second and later lines removed.
fn remove_superfluous_starting_whitespace(contents: &str) -> Result<String, Thrown> {
    let mut lines = utils::preg_split(&LINE_BREAK, contents, -1, false)?;
    // If there is only one line then we don't have lines with superfluous
    // whitespace and can use the contents as-is.
    if lines.len() <= 1 {
        return Ok(contents.to_owned());
    }
    // Determine how many whitespace characters need to be stripped.
    let mut starting_space_count = 9_999_999;
    for line in &lines[1..] {
        // Lines with a no length do not count as they are not indented at
        // all.
        if php_trim(line).is_empty() {
            continue;
        }
        // The number of prefixing spaces: the difference in line length
        // before and after an ltrim.
        starting_space_count = starting_space_count.min(line.len() - php_ltrim(line).len());
    }
    // Strip the number of spaces from each line.
    if starting_space_count > 0 {
        for line in &mut lines[1..] {
            *line = line
                .get(starting_space_count..)
                .unwrap_or_default()
                .to_owned();
        }
    }
    Ok(lines.join("\n"))
}

const WHITESPACE: [char; 6] = [' ', '\t', '\n', '\r', '\0', '\x0B'];

fn php_trim(text: &str) -> &str {
    text.trim_matches(WHITESPACE)
}

fn php_ltrim(text: &str) -> &str {
    text.trim_start_matches(WHITESPACE)
}
