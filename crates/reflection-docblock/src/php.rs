//! PHP functions that php2rust-compatibility-tools does not have.
//!
//! At the pinned revision these are `preg_split()`, `vsprintf()`
//! with `%s` conversions, `wordwrap()`, `var_export()` of a scalar and
//! `filter_var($value, FILTER_VALIDATE_EMAIL)`. Written from PHP's manual
//! and checked against PHP 8.4.27 (tests/data/php.json). What is not
//! reproduced is refused, never approximated.
//!
//! Upstream: none

use php_pcre::Pcre;
use php_value::Thrown;
use php_value::numeric::var_export_float;

use crate::exception::{PregError, pcre_exception_from_php_error};

/// `preg_split($pattern, $subject, $limit, $flags)`.
///
/// The flags are `0` or `PREG_SPLIT_DELIM_CAPTURE`. A `limit` of `-1` or `0` is no limit. An
/// empty match does not split (the patterns of this library never match
/// the empty string).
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
    let bytes = subject.as_bytes();
    let mut pieces = Vec::new();
    let mut last = 0;
    let mut offset = 0;
    let mut left = if limit <= 0 { None } else { Some(limit) };
    while left.is_none_or(|n| n > 1) && offset <= bytes.len() {
        let groups = pattern
            .captures_from(bytes, offset)
            .map_err(|_| pcre_exception_from_php_error(PregError::BadUtf8))?;
        let Some(groups) = groups else {
            break;
        };
        let Some((start, end)) = groups.first().copied().flatten() else {
            break;
        };
        if start == end {
            offset = next_char(subject, end);
            continue;
        }
        pieces.push(subject[last..start].to_owned());
        if delim_capture {
            let count = groups.iter().rposition(Option::is_some).unwrap_or(0);
            for group in groups.iter().take(count + 1).skip(1) {
                pieces.push(group.map_or_else(String::new, |(s, e)| subject[s..e].to_owned()));
            }
        }
        last = end;
        offset = end;
        left = left.map(|n| n - 1);
    }
    pieces.push(subject[last..].to_owned());
    Ok(pieces)
}

/// The byte offset after the character at `offset`.
fn next_char(subject: &str, offset: usize) -> usize {
    subject[offset..]
        .chars()
        .next()
        .map_or(offset + 1, |c| offset + c.len_utf8())
}

/// `vsprintf($format, $values)` for formats made of text, `%%`, `%s` and
/// `%N$s`.
///
/// # Errors
///
/// PHP's `ValueError` when a conversion refers to a missing value, and
/// an `Unsupported` error for a conversion this port does not reproduce.
pub fn vsprintf(format: &str, values: &[String]) -> Result<String, Thrown> {
    let mut out = String::with_capacity(format.len());
    let mut next = 0;
    let mut chars = format.char_indices().peekable();
    while let Some((_, c)) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        if chars.next_if(|&(_, c)| c == '%').is_some() {
            out.push('%');
            continue;
        }
        let mut number = String::new();
        while let Some((_, d)) = chars.next_if(|(_, d)| d.is_ascii_digit()) {
            number.push(d);
        }
        let index = if number.is_empty() {
            next += 1;
            next - 1
        } else {
            if chars.next_if(|&(_, c)| c == '$').is_none() {
                return Err(unsupported(format));
            }
            let position: usize = number.parse().map_err(|_| unsupported(format))?;
            if position == 0 {
                return Err(Thrown::new(
                    "ValueError",
                    "Argument number specifier must be greater than zero and less than 2147483647",
                    0,
                ));
            }
            position - 1
        };
        if chars.next_if(|&(_, c)| c == 's').is_none() {
            return Err(unsupported(format));
        }
        let Some(value) = values.get(index) else {
            return Err(Thrown::new(
                "ValueError",
                format!(
                    "The arguments array must contain {} items, {} given",
                    index + 1,
                    values.len()
                ),
                0,
            ));
        };
        out.push_str(value);
    }
    Ok(out)
}

fn unsupported(format: &str) -> Thrown {
    Thrown::new(
        "Unsupported",
        format!("vsprintf() format not reproduced by this port: {format}"),
        0,
    )
}

/// `wordwrap($string, $width)`: the break is `"\n"` and long words are
/// not cut.
#[must_use]
pub fn wordwrap(text: &str, width: usize) -> String {
    let mut out = text.as_bytes().to_vec();
    let bytes = text.as_bytes();
    let mut line_start = 0;
    let mut last_space = 0;
    for (current, &byte) in bytes.iter().enumerate() {
        if byte == b'\n' {
            line_start = current + 1;
            last_space = current + 1;
        } else if byte == b' ' {
            if current - line_start >= width {
                out[current] = b'\n';
                line_start = current + 1;
            }
            last_space = current;
        } else if current - line_start >= width && line_start != last_space {
            out[last_space] = b'\n';
            line_start = last_space + 1;
        }
    }
    // Only ASCII spaces were replaced by ASCII newlines.
    String::from_utf8(out).unwrap_or_else(|_| text.to_owned())
}

/// A scalar for `var_export()`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Scalar<'a> {
    /// `null`
    Null,
    /// A bool.
    Bool(bool),
    /// An int.
    Int(i64),
    /// A float.
    Float(f64),
    /// A string.
    String(&'a str),
}

/// `var_export($value, true)` of a scalar.
#[must_use]
pub fn var_export(value: Scalar<'_>) -> String {
    match value {
        Scalar::Null => "NULL".to_owned(),
        Scalar::Bool(true) => "true".to_owned(),
        Scalar::Bool(false) => "false".to_owned(),
        Scalar::Int(value) => value.to_string(),
        Scalar::Float(value) => var_export_float(value),
        Scalar::String(value) => {
            let escaped = value.replace('\\', "\\\\").replace('\'', "\\'");
            format!("'{}'", escaped.replace('\0', "' . \"\\0\" . '"))
        }
    }
}

/// `filter_var($email, FILTER_VALIDATE_EMAIL) !== false`.
///
/// This port knows an address with a dot-atom local part and a host name: at most 64 bytes before
/// the `@`, ASCII "atext" characters in dot-separated atoms, then labels
/// of letters, digits and inner hyphens (at most 63 bytes each).
///
/// # Errors
///
/// An `Unsupported` error for a quoted local part (`"..."@`) or an
/// address literal (`@[...]`), which PHP also accepts but this port does
/// not reproduce.
pub fn validate_email(email: &str) -> Result<bool, Thrown> {
    let Some((local, domain)) = email.rsplit_once('@') else {
        return Ok(false);
    };
    if local.starts_with('"') || domain.starts_with('[') {
        return Err(Thrown::new(
            "Unsupported",
            format!(
                "FILTER_VALIDATE_EMAIL of a quoted local part or an address literal is not reproduced by this port: {email}"
            ),
            0,
        ));
    }
    let atext = |c: char| c.is_ascii_alphanumeric() || "!#$%&'*+/=?^_`{|}~-".contains(c);
    let local_ok = !local.is_empty()
        && local.len() <= 64
        && local
            .split('.')
            .all(|atom| !atom.is_empty() && atom.chars().all(atext));
    let label_ok = |label: &str| {
        !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    };
    let domain_ok = !domain.is_empty() && domain.len() <= 253 && domain.split('.').all(label_ok);
    Ok(local_ok && domain_ok)
}
