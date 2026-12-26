//! Port of `phpDocumentor\Reflection\Utils`.
//!
//! Upstream: phpdocumentor/reflection-docblock src/Utils.php

use php2rs_compatibility_tools::regex::Pcre;
use php2rs_compatibility_tools::value::Thrown;

use crate::php;

/// `Utils::pregSplit($pattern, $subject, $limit, $flags)`: the pattern is
/// compiled by the caller; `delim_capture` is `PREG_SPLIT_DELIM_CAPTURE`.
///
/// # Errors
///
/// A `PcreException` when matching fails.
pub fn preg_split(
    pattern: &Pcre,
    subject: &str,
    limit: i64,
    delim_capture: bool,
) -> Result<Vec<String>, Thrown> {
    php::preg_split(pattern, subject, limit, delim_capture)
}

/// A pattern of this library, compiled once.
///
/// # Panics
///
/// Never: the patterns are constants, checked by the tests.
pub fn pattern(pattern: &str) -> Pcre {
    match Pcre::new(pattern.as_bytes()) {
        Ok(pcre) => pcre,
        Err(e) => panic!("invalid pattern {pattern}: {e}"),
    }
}

/// `preg_match($pattern, $subject, $matches)`: the groups of the first match.
///
/// A group that did not take part is `None`; no match is `None`. A matching error is no match, as `preg_match()`
/// returning `false` is to the callers of this library.
pub fn captures<'s>(pattern: &Pcre, subject: &'s str) -> Option<Vec<Option<&'s str>>> {
    let groups = pattern.captures_from(subject.as_bytes(), 0).ok()??;
    Some(
        groups
            .into_iter()
            .map(|group| group.and_then(|(start, end)| subject.get(start..end)))
            .collect(),
    )
}

/// `trim($text)`: PHP's default characters (space, `\t`, `\n`, `\r`,
/// NUL and `\v`).
#[must_use]
pub fn trim(text: &str) -> &str {
    text.trim_matches([' ', '\t', '\n', '\r', '\0', '\x0B'])
}
