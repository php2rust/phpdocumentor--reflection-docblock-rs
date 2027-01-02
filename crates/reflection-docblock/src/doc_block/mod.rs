//! Port of `phpDocumentor\Reflection\DocBlock`: a parsed doc comment,
//! and the `DocBlock\` namespace.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock.php

pub mod description;
pub mod description_factory;
pub mod example_finder;
pub mod serializer;
pub mod standard_tag_factory;
pub mod tag;
pub mod tag_factory;
pub mod tags;

use std::ptr;

use php2rs_phpdocumentor_reflection_common::Location;
use php2rs_phpdocumentor_type_resolver::Context;

use crate::doc_block::description::Description;
use crate::doc_block::tag::{Tag, TagWithType};

/// `phpDocumentor\Reflection\DocBlock`: a parsed doc comment, and the
/// `DocBlock\` namespace.
#[derive(Debug, Clone, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "upstream's two template markers"
)]
pub struct DocBlock {
    summary: String,
    description: Description,
    tags: Vec<Box<dyn Tag>>,
    context: Option<Context>,
    location: Option<Location>,
    is_template_start: bool,
    is_template_end: bool,
}

impl Default for DocBlock {
    fn default() -> Self {
        Self::new("", None, Vec::new(), None, None, false, false)
    }
}

impl DocBlock {
    /// `new DocBlock($summary, $description, $tags, $context, $location,
    /// $isTemplateStart, $isTemplateEnd)`.
    #[must_use]
    #[expect(clippy::fn_params_excessive_bools, reason = "upstream's constructor")]
    pub fn new(
        summary: &str,
        description: Option<Description>,
        tags: Vec<Box<dyn Tag>>,
        context: Option<Context>,
        location: Option<Location>,
        is_template_start: bool,
        is_template_end: bool,
    ) -> Self {
        Self {
            summary: summary.to_owned(),
            description: description.unwrap_or_else(|| Description::new("", Vec::new())),
            tags,
            context,
            location,
            is_template_start,
            is_template_end,
        }
    }

    /// `getSummary()`: the first line or paragraph.
    #[must_use]
    pub fn get_summary(&self) -> &str {
        &self.summary
    }

    /// `getDescription()`.
    #[must_use]
    pub const fn get_description(&self) -> &Description {
        &self.description
    }

    /// `getContext()`.
    #[must_use]
    pub const fn get_context(&self) -> Option<&Context> {
        self.context.as_ref()
    }

    /// `getLocation()`.
    #[must_use]
    pub const fn get_location(&self) -> Option<&Location> {
        self.location.as_ref()
    }

    /// `isTemplateStart()`.
    #[must_use]
    pub const fn is_template_start(&self) -> bool {
        self.is_template_start
    }

    /// `isTemplateEnd()`.
    #[must_use]
    pub const fn is_template_end(&self) -> bool {
        self.is_template_end
    }

    /// `getTags()`.
    #[must_use]
    pub fn get_tags(&self) -> &[Box<dyn Tag>] {
        &self.tags
    }

    /// `getTagsByName($name)`: the name is without the `@`.
    #[must_use]
    pub fn get_tags_by_name(&self, name: &str) -> Vec<&dyn Tag> {
        self.tags
            .iter()
            .map(AsRef::as_ref)
            .filter(|tag| tag.get_name() == name)
            .collect()
    }

    /// `getTagsWithTypeByName($name)`: the tags with this name that have a
    /// type, such as `@param` and `@return`.
    #[must_use]
    pub fn get_tags_with_type_by_name(&self, name: &str) -> Vec<&dyn TagWithType> {
        self.get_tags_by_name(name)
            .into_iter()
            .filter_map(Tag::as_tag_with_type)
            .collect()
    }

    /// `hasTag($name)`.
    #[must_use]
    pub fn has_tag(&self, name: &str) -> bool {
        self.tags.iter().any(|tag| tag.get_name() == name)
    }

    /// `removeTag($tagToRemove)`: removes that tag object (`===`), if this
    /// docblock holds it.
    ///
    /// The tag is given by its address (take it from [`Self::get_tags`]),
    /// as a borrow of a tag inside this docblock cannot live across the
    /// `&mut self` call. The pointer is only compared, never read.
    pub fn remove_tag(&mut self, tag_to_remove: *const dyn Tag) {
        if let Some(position) = self
            .tags
            .iter()
            .position(|tag| ptr::addr_eq(tag.as_ref(), tag_to_remove))
        {
            self.tags.remove(position);
        }
    }
}
