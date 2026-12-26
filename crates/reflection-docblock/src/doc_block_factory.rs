//! Port of `DocBlockFactory` and `DocBlockFactoryInterface`: a doc
//! comment into a [`DocBlock`].
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlockFactory.php src/DocBlockFactoryInterface.php

use std::sync::LazyLock;

use php2rs_compatibility_tools::regex::Pcre;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_reflection_common::Location;
use php2rs_phpdocumentor_type_resolver::{Context, FqsenResolver};

use crate::assert;
use crate::doc_block::DocBlock;
use crate::doc_block::description_factory::DescriptionFactory;
use crate::doc_block::standard_tag_factory::{StandardTagFactory, TagHandler};
use crate::doc_block::tag::Tag;
use crate::doc_block::tag_factory::TagFactory;
use crate::exception::ASSERT_EXCEPTION;
use crate::utils::{captures, pattern, trim};

static STRIP: LazyLock<Pcre> =
    LazyLock::new(|| pattern(r"#[ \t]*(?:\/\*\*|\*\/|\*)?[ \t]?(.*)?#u"));
static TRAILING_SPACE: LazyLock<Pcre> = LazyLock::new(|| pattern(r"/\h*$/Sum"));
static SPLIT: LazyLock<Pcre> = LazyLock::new(|| {
    pattern(
        r"/
            \A
            # 1. Extract the template marker
            (?:(\#\@\+|\#\@\-)\n?)?

            # 2. Extract the summary
            (?:
              (?! @\pL ) # The summary may not start with an @
              (
                [^\n.]+
                (?:
                  (?! \. \n | \n{2} )     # End summary upon a dot followed by newline or two newlines
                  [\n.]* (?! [ \t]* @\pL ) # End summary when an @ is found as first character on a new line
                  [^\n.]+                 # Include anything else
                )*
                \.?
              )?
            )

            # 3. Extract the description
            (?:
              \s*        # Some form of whitespace _must_ precede a description because a summary must be there
              (?! @\pL ) # The description may not start with an @
              (
                [^\n]+
                (?: \n+
                  (?! [ \t]* @\pL ) # End description when an @ is found as first character on a new line
                  [^\n]+            # Include anything else
                )*
              )
            )?

            # 4. Extract the tags (anything that follows)
            (\s+ [\s\S]*)? # everything that follows
            /ux",
    )
});

/// What `DocBlockFactory::create()` reads a doc comment from: an object
/// with a `getDocComment()` method (a reflector).
pub trait DocCommentSource {
    /// `getDocComment()`: `None` is PHP's `false`.
    fn get_doc_comment(&self) -> Option<String>;
}

/// `DocBlockFactory`. The description factory of PHP's constructor is
/// made from the tag factory when needed.
#[derive(Debug)]
pub struct DocBlockFactory<T: TagFactory = StandardTagFactory> {
    tag_factory: T,
}

impl DocBlockFactory {
    /// `DocBlockFactory::createInstance()`.
    ///
    /// # Errors
    ///
    /// As [`DocBlockFactory::register_tag_handler()`].
    pub fn create_instance(additional_tags: Vec<(String, TagHandler)>) -> Result<Self, Thrown> {
        let mut factory = Self::new(StandardTagFactory::create_instance(FqsenResolver::new()));
        for (tag_name, tag_handler) in additional_tags {
            factory.register_tag_handler(&tag_name, tag_handler)?;
        }
        Ok(factory)
    }
}

impl<T: TagFactory> DocBlockFactory<T> {
    /// `new DocBlockFactory($descriptionFactory, $tagFactory)`.
    #[must_use]
    pub const fn new(tag_factory: T) -> Self {
        Self { tag_factory }
    }

    /// The tag factory.
    #[must_use]
    pub const fn tag_factory(&self) -> &T {
        &self.tag_factory
    }

    /// `create($docblock, $context, $location)` for a string.
    ///
    /// # Errors
    ///
    /// A `Webmozart\Assert\InvalidArgumentException` for an empty doc
    /// comment; the errors of the tag and description factories.
    pub fn create(
        &self,
        docblock: &str,
        context: Option<&Context>,
        location: Option<Location>,
    ) -> Result<DocBlock, Thrown> {
        assert::string_not_empty(docblock)?;
        let default_context = Context::new("", Vec::new());
        let context = context.unwrap_or(&default_context);
        let [template_marker, summary, description, tags] =
            Self::split_doc_block(&Self::strip_doc_comment(docblock));
        let description = if description.is_empty() || description == "0" {
            None
        } else {
            Some(DescriptionFactory::new(&self.tag_factory).create(&description, Some(context))?)
        };
        Ok(DocBlock::new(
            &summary,
            description,
            self.parse_tag_block(&tags, context)?,
            Some(context.clone()),
            location,
            template_marker == "#@+",
            template_marker == "#@-",
        ))
    }

    /// `create($docblock, $context, $location)` for an object with a
    /// `getDocComment()` method.
    ///
    /// # Errors
    ///
    /// A `Webmozart\Assert\InvalidArgumentException` when the object has
    /// no doc comment; as [`DocBlockFactory::create()`].
    pub fn create_from(
        &self,
        docblock: &dyn DocCommentSource,
        context: Option<&Context>,
        location: Option<Location>,
    ) -> Result<DocBlock, Thrown> {
        let Some(comment) = docblock.get_doc_comment() else {
            return Err(Thrown::new(
                ASSERT_EXCEPTION,
                "Expected a string. Got: boolean",
                0,
            ));
        };
        self.create(&comment, context, location)
    }

    /// `registerTagHandler($tagName, $handler)`.
    ///
    /// # Errors
    ///
    /// As [`TagFactory::register_tag_handler()`].
    pub fn register_tag_handler(
        &mut self,
        tag_name: &str,
        handler: TagHandler,
    ) -> Result<(), Thrown> {
        self.tag_factory.register_tag_handler(tag_name, handler)
    }

    /// `stripDocComment($comment)`: the text without `/**`, `*/` and
    /// the leading `*` of each line.
    fn strip_doc_comment(comment: &str) -> String {
        let stripped = STRIP.replace(comment.as_bytes(), b"$1").map_or_else(
            |_| comment.to_owned(),
            |bytes| String::from_utf8_lossy(&bytes).into_owned(),
        );
        let mut comment = trim(&stripped).to_owned();
        // reg ex above is not able to remove */ from a single line docblock
        if let Some(head) = comment.strip_suffix("*/") {
            comment = trim(head).to_owned();
        }
        comment.replace("\r\n", "\n").replace('\r', "\n")
    }

    /// `splitDocBlock($comment)`: the template marker, the summary, the
    /// description and the tag block.
    fn split_doc_block(comment: &str) -> [String; 4] {
        if comment.starts_with('@') {
            return [
                String::new(),
                String::new(),
                String::new(),
                comment.to_owned(),
            ];
        }
        // clears all extra horizontal whitespace from the line endings to prevent parsing issues
        let comment = TRAILING_SPACE.replace(comment.as_bytes(), b"").map_or_else(
            |_| comment.to_owned(),
            |bytes| String::from_utf8_lossy(&bytes).into_owned(),
        );
        let matches = captures(&SPLIT, &comment).unwrap_or_default();
        let part = |i: usize| matches.get(i).copied().flatten().unwrap_or("").to_owned();
        [part(1), part(2), part(3), part(4)]
    }

    /// `parseTagBlock($tags, $context)`.
    fn parse_tag_block(&self, tags: &str, context: &Context) -> Result<Vec<Box<dyn Tag>>, Thrown> {
        let Some(tags) = Self::filter_tag_block(tags)? else {
            return Ok(Vec::new());
        };
        Self::split_tag_block_into_tag_lines(tags)
            .iter()
            .map(|tag_line| self.tag_factory.create(trim(tag_line), Some(context)))
            .collect()
    }

    /// `splitTagBlockIntoTagLines($tags)`. The block starts with `@`, so
    /// the first line is a tag line.
    fn split_tag_block_into_tag_lines(tags: &str) -> Vec<String> {
        let mut result: Vec<String> = Vec::new();
        for tag_line in tags.split('\n') {
            match result.last_mut() {
                Some(last) if !tag_line.starts_with('@') => {
                    last.push('\n');
                    last.push_str(tag_line);
                }
                _ => result.push(tag_line.to_owned()),
            }
        }
        result
    }

    /// `filterTagBlock($tags)`.
    fn filter_tag_block(tags: &str) -> Result<Option<&str>, Thrown> {
        let tags = trim(tags);
        if tags.is_empty() || tags == "0" {
            return Ok(None);
        }
        if !tags.starts_with('@') {
            return Err(Thrown::new(
                "LogicException",
                format!("A tag block started with text instead of an at-sign(@): {tags}"),
                0,
            ));
        }
        Ok(Some(tags))
    }
}
