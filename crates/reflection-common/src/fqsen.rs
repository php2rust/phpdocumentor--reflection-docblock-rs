//! Port of phpDocumentor\Reflection\Fqsen.php: a Fully Qualified
//! Structural Element Name, as defined by PSR-5.
//!
//! Upstream: phpdocumentor/reflection-common src/Fqsen.php

use std::fmt;
use std::sync::LazyLock;

use php2rs_compatibility_tools::regex::Pcre;
use php2rs_compatibility_tools::value::Thrown;

/// The pattern an FQSEN must match: group 2 is the name of a member.
static FQSEN: LazyLock<Option<Pcre>> = LazyLock::new(|| {
    Pcre::new(
        br"/^\\([a-zA-Z_\x7f-\xff][a-zA-Z0-9_\x7f-\xff\\]*)?(?:[:]{2}\$?([a-zA-Z_\x7f-\xff][a-zA-Z0-9_\x7f-\xff]*))?(?:\(\))?$/",
    )
    .ok()
});

/// Value Object for Fqsen.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Fqsen {
    /// The full qualified name.
    fqsen: String,
    /// The name of the element without path.
    name: String,
}

impl Fqsen {
    /// Initializes the object.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` when `fqsen` is not matching the
    /// format.
    pub fn new(fqsen: &str) -> Result<Self, Thrown> {
        let invalid = || {
            Thrown::new(
                "InvalidArgumentException",
                format!("\"{fqsen}\" is not a valid Fqsen."),
                0,
            )
        };
        let groups = FQSEN
            .as_ref()
            .and_then(|pattern| pattern.captures_from(fqsen.as_bytes(), 0).ok())
            .flatten()
            .ok_or_else(invalid)?;

        let name = if let Some(Some((start, end))) = groups.get(2) {
            fqsen[*start..*end].to_owned()
        } else if fqsen == "\\" {
            String::new()
        } else {
            let last = fqsen.rsplit('\\').next().unwrap_or(fqsen);
            last.trim_matches(['(', ')']).to_owned()
        };

        Ok(Self {
            fqsen: fqsen.to_owned(),
            name,
        })
    }

    /// Returns the name of the element without path.
    #[must_use]
    pub fn get_name(&self) -> &str {
        &self.name
    }
}

/// `__toString()`: the full qualified name.
impl fmt::Display for Fqsen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.fqsen)
    }
}
