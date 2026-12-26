//! Port of `Tags\Since`.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Since.php

use std::fmt;
use std::sync::LazyLock;

use php2rs_compatibility_tools::regex::Pcre;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_type_resolver::Context;

use crate::assert;
use crate::doc_block::description::Description;
use crate::doc_block::description_factory::DescriptionFactory;
use crate::doc_block::tag::{Tag, tag_boilerplate, text_and_description};
use crate::utils::{captures, pattern};

/// `Since::REGEX_VECTOR`: a release version (`1.0`) or a VCS one
/// (`GIT: $Id$`).
pub const REGEX_VECTOR: &str = r#"(?:
        # Normal release vectors.
        \d\S*
        |
        # VCS version vectors. Per PHPCS, they are expected to
        # follow the form of the VCS name, followed by ":", followed
        # by the version vector itself.
        # By convention, popular VCSes like CVS, SVN and GIT use "$"
        # around the actual version vector.
        [^\s\:]+\:\s*\$[^\$]+\$
    )"#;

static VERSION: LazyLock<Pcre> =
    LazyLock::new(|| pattern(&format!(r"/^({REGEX_VECTOR})\s*(.+)?$/sux")));

/// `Tags\Since`: `@since [version] [description]`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Since {
    version: Option<String>,
    description: Option<Description>,
}

impl Since {
    /// `new Since($version, $description)`.
    ///
    /// # Errors
    ///
    /// A `Webmozart\Assert\InvalidArgumentException` for an empty
    /// version.
    pub fn new(version: Option<&str>, description: Option<Description>) -> Result<Self, Thrown> {
        if let Some(version) = version {
            assert::not_empty(version)?;
        }
        Ok(Self {
            version: version.map(str::to_owned),
            description,
        })
    }

    /// `getVersion()`.
    #[must_use]
    pub fn get_version(&self) -> Option<&str> {
        self.version.as_deref()
    }

    /// `create($body, $descriptionFactory, $context)`: `None` for a body
    /// that does not start with a version.
    ///
    /// # Errors
    ///
    /// A `Webmozart\Assert\InvalidArgumentException` without a description
    /// factory; the errors of the description factory.
    pub fn create(
        body: Option<&str>,
        description_factory: Option<&DescriptionFactory<'_>>,
        context: Option<&Context>,
    ) -> Result<Option<Self>, Thrown> {
        let Some(body) = body.filter(|body| !body.is_empty()) else {
            return Ok(Some(Self::default()));
        };
        let Some(matches) = captures(&VERSION, body) else {
            return Ok(None);
        };
        let description_factory = assert::not_null(description_factory)?;
        Self::new(
            matches.get(1).copied().flatten(),
            Some(
                description_factory
                    .create(matches.get(2).copied().flatten().unwrap_or(""), context)?,
            ),
        )
        .map(Some)
    }
}

impl fmt::Display for Since {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        text_and_description(
            f,
            self.version.as_deref().unwrap_or(""),
            self.description.as_ref(),
        )
    }
}

impl Tag for Since {
    fn get_name(&self) -> &'static str {
        "since"
    }

    fn get_description(&self) -> Option<&Description> {
        self.description.as_ref()
    }

    tag_boilerplate!();
}
