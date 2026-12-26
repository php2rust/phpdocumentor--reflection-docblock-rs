//! Port of `Tags\Author`.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Author.php

use std::fmt;
use std::sync::LazyLock;

use php2rs_compatibility_tools::regex::Pcre;
use php2rs_compatibility_tools::value::filter::{FILTER_VALIDATE_EMAIL, filter_var};
use php2rs_compatibility_tools::value::{Thrown, Value};

use crate::doc_block::tag::{Tag, tag_boilerplate};
use crate::exception::invalid_argument;
use crate::utils::{captures, pattern, trim};

static SPLIT: LazyLock<Pcre> = LazyLock::new(|| pattern(r"/^([^\<]*)(?:\<([^\>]*)\>)?$/u"));

/// `Tags\Author`: `@author Name <e-mail>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Author {
    author_name: String,
    author_email: String,
}

impl Author {
    /// `new Author($authorName, $authorEmail)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` for an e-mail address that
    /// `filter_var(FILTER_VALIDATE_EMAIL)` refuses.
    pub fn new(author_name: &str, author_email: &str) -> Result<Self, Thrown> {
        let email = Value::from(author_email);
        if email.is_truthy()
            && !filter_var(&email, FILTER_VALIDATE_EMAIL, &Value::Null)
                .is_ok_and(|address| address.is_truthy())
        {
            return Err(invalid_argument(
                "The author tag does not have a valid e-mail address",
            ));
        }
        Ok(Self {
            author_name: author_name.to_owned(),
            author_email: author_email.to_owned(),
        })
    }

    /// `create($body)`: `None` for a body that is not `Name <e-mail>`.
    ///
    /// # Errors
    ///
    /// As [`Author::new()`].
    pub fn create(body: &str) -> Result<Option<Self>, Thrown> {
        let Some(matches) = captures(&SPLIT, body) else {
            return Ok(None);
        };
        let author_name = trim(matches.get(1).copied().flatten().unwrap_or(""));
        let email = trim(matches.get(2).copied().flatten().unwrap_or(""));
        Self::new(author_name, email).map(Some)
    }

    /// `getAuthorName()`.
    #[must_use]
    pub fn get_author_name(&self) -> &str {
        &self.author_name
    }

    /// `getEmail()`.
    #[must_use]
    pub fn get_email(&self) -> &str {
        &self.author_email
    }
}

impl fmt::Display for Author {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.author_name)?;
        // `'0'` is false in PHP.
        if !matches!(self.author_email.as_str(), "" | "0") {
            if !self.author_name.is_empty() {
                f.write_str(" ")?;
            }
            write!(f, "<{}>", self.author_email)?;
        }
        Ok(())
    }
}

impl Tag for Author {
    fn get_name(&self) -> &'static str {
        "author"
    }

    tag_boilerplate!();
}
