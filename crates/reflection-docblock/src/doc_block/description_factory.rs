//! Port of `DocBlock\DescriptionFactory`: a description text parsed into
//! a [`Description`], its inline tags (`{@link ...}`) made by a tag
//! factory.
//!
//! PHP's pattern for an inline tag matches nested braces with a
//! recursive group (`(?1)`), which the module `regex` of
//! `php2rs-compatibility-tools` does not translate; [`InlineTags`] matches
//! the same text by hand.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/DescriptionFactory.php

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::LazyLock;

use php2rs_compatibility_tools::regex::Pcre;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_type_resolver::Context;

use crate::doc_block::description::Description;
use crate::doc_block::tags::factory::Factory;
use crate::stack::with_room;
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
            tags.push(with_room(|| self.tag_factory.create(&tokens[i], context))?);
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
    let mut inline_tags = InlineTags::new(&contents);
    let mut tokens = Vec::new();
    let mut last = 0;
    let mut offset = 0;
    while let Some(found) = contents[offset..].find('{') {
        let start = offset + found;
        match inline_tags.end(start) {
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

/// The ends of the inline tags in a text, as PHP's pattern matches them:
///
/// ```text
/// \{ (?!(?:@\}|@\*\}) ) (\@ [^{}]* (?: (?: \{(?1)?\} | \{ ) [^{}]* )* ) \}
/// ```
///
/// The group is greedy and backtracks: a nested `{` takes its matching
/// `}` when it can, else stands alone; the tag ends at the last `}` that
/// lets the whole pattern match.
struct InlineTags<'a> {
    bytes: &'a [u8],
    /// For each `{` that was needed: the first of its ends. The answers
    /// are kept, because a search without them takes a time that doubles
    /// with each pair of braces.
    first: HashMap<usize, Option<usize>>,
    /// For each `{` that was needed: each `}` before which the repetitions
    /// of the group can end when they start at this `{`, greediest first
    /// (PCRE's backtracking order).
    ends: HashMap<usize, Vec<usize>>,
}

impl<'a> InlineTags<'a> {
    fn new(contents: &'a str) -> Self {
        Self {
            bytes: contents.as_bytes(),
            first: HashMap::new(),
            ends: HashMap::new(),
        }
    }

    /// The end (after the `}`) of an inline tag that starts with the `{`
    /// at `start`.
    fn end(&mut self, start: usize) -> Option<usize> {
        let rest = &self.bytes[start + 1..];
        if rest.starts_with(b"@}") || rest.starts_with(b"@*}") || !rest.starts_with(b"@") {
            return None;
        }
        self.first_from(start + 2).map(|end| end + 1)
    }

    /// The position of the next `{` or `}`.
    fn next_brace(&self, position: usize) -> Option<usize> {
        self.bytes[position..]
            .iter()
            .position(|&b| b == b'{' || b == b'}')
            .map(|i| position + i)
    }

    /// The first end of `[^{}]* (?: (?: \{(?1)?\} | \{ ) [^{}]* )*` from
    /// `position`: where the group ends if nothing after it fails.
    fn first_from(&mut self, position: usize) -> Option<usize> {
        let brace = self.next_brace(position)?;
        if self.bytes[brace] == b'}' {
            return Some(brace);
        }
        if let Some(&first) = self.first.get(&brace) {
            return first;
        }
        let first = with_room(|| self.find_first(brace));
        self.first.insert(brace, first);
        first
    }

    /// The first end for the `{` at `position`: after `\{(?1)\}` for each
    /// way the recursion can end, then after `\{\}`, then after a lone
    /// `\{`.
    fn find_first(&mut self, position: usize) -> Option<usize> {
        match self.bytes.get(position + 1) {
            Some(b'@') => {
                if let Some(end) = self.first_from(position + 2) {
                    if let Some(first) = self.first_from(end + 1) {
                        return Some(first);
                    }
                    for end in self.ends_from(position + 2).into_iter().skip(1) {
                        if let Some(first) = self.first_from(end + 1) {
                            return Some(first);
                        }
                    }
                }
            }
            Some(b'}') => {
                if let Some(first) = self.first_from(position + 2) {
                    return Some(first);
                }
            }
            _ => {}
        }
        self.first_from(position + 1)
    }

    /// All the ends from `position`, in the order of
    /// [`InlineTags::find_first`].
    fn ends_from(&mut self, position: usize) -> Vec<usize> {
        let Some(brace) = self.next_brace(position) else {
            return Vec::new();
        };
        if self.bytes[brace] == b'}' {
            return vec![brace];
        }
        if let Some(ends) = self.ends.get(&brace) {
            return ends.clone();
        }
        let ends = with_room(|| self.find_ends(brace));
        self.ends.insert(brace, ends.clone());
        ends
    }

    /// All the ends for the `{` at `position`.
    fn find_ends(&mut self, position: usize) -> Vec<usize> {
        let mut after_braces = Vec::new();
        match self.bytes.get(position + 1) {
            Some(b'@') => {
                after_braces.extend(self.ends_from(position + 2).iter().map(|end| end + 1));
            }
            Some(b'}') => after_braces.push(position + 2),
            _ => {}
        }
        after_braces.push(position + 1);
        let mut seen = HashSet::new();
        let mut ends = Vec::new();
        for after in after_braces {
            ends.extend(
                self.ends_from(after)
                    .into_iter()
                    .filter(|&end| seen.insert(end)),
            );
        }
        ends
    }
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
