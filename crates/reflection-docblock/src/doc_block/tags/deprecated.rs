//! Port of `Tags\Deprecated`.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Deprecated.php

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

/// `Deprecated::REGEX_VECTOR`: a release version (`1.0`) or a VCS one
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

/// `Tags\Deprecated`: `@deprecated [version] [description]`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Deprecated {
    version: Option<String>,
    description: Option<Description>,
}

impl Deprecated {
    /// `new Deprecated($version, $description)`.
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

    /// `create($body, $descriptionFactory, $context)`: a body without a
    /// version is all description.
    ///
    /// # Errors
    ///
    /// A `Webmozart\Assert\InvalidArgumentException` for a version without
    /// a description factory; the errors of the description factory.
    pub fn create(
        body: Option<&str>,
        description_factory: Option<&DescriptionFactory<'_>>,
        context: Option<&Context>,
    ) -> Result<Self, Thrown> {
        let Some(body) = body.filter(|body| !body.is_empty()) else {
            return Ok(Self::default());
        };
        let Some(matches) = captures(&VERSION, body) else {
            let description = match description_factory {
                Some(factory) => Some(factory.create(body, context)?),
                None => None,
            };
            return Self::new(None, description);
        };
        let description_factory = assert::not_null(description_factory)?;
        Self::new(
            matches.get(1).copied().flatten(),
            Some(
                description_factory
                    .create(matches.get(2).copied().flatten().unwrap_or(""), context)?,
            ),
        )
    }
}

impl fmt::Display for Deprecated {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        text_and_description(
            f,
            self.version.as_deref().unwrap_or(""),
            self.description.as_ref(),
        )
    }
}

impl Tag for Deprecated {
    fn get_name(&self) -> &'static str {
        "deprecated"
    }

    fn get_description(&self) -> Option<&Description> {
        self.description.as_ref()
    }

    tag_boilerplate!();
}
