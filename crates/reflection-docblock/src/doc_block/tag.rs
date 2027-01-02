//! Port of the `DocBlock\Tag` interface, `Tags\BaseTag` and
//! `Tags\TagWithType`.
//!
//! A tag is a `Box<dyn Tag>`. `__toString()` is `Display`; `instanceof` a
//! tag class is a downcast with [`Tag::as_any()`]. A tag's `create()` is
//! a function of its type (see `StandardTagFactory` for how a factory
//! calls it).
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tag.php src/DocBlock/Tags/BaseTag.php src/DocBlock/Tags/TagWithType.php

use std::any::Any;
use std::fmt;

use php2rs_phpdocumentor_type_resolver::Type;

use crate::doc_block::description::Description;
use crate::doc_block::tags::formatter::{Formatter, PassthroughFormatter};

/// `DocBlock\Tag`: one tag of a doc comment. `Display` writes it without the
/// `@` and the name.
pub trait Tag: fmt::Display + fmt::Debug + Any + Send + Sync {
    /// `getName()`.
    fn get_name(&self) -> &str;

    /// `getDescription()` of a `BaseTag`; `None` for another tag, or a
    /// tag without a description.
    fn get_description(&self) -> Option<&Description> {
        None
    }

    /// The tag as a `TagWithType`, if it is one.
    fn as_tag_with_type(&self) -> Option<&dyn TagWithType> {
        None
    }

    /// The tag, for a downcast (`instanceof`).
    fn as_any(&self) -> &dyn Any;

    /// A copy of the tag.
    fn clone_box(&self) -> Box<dyn Tag>;

    /// `$this == $other`: the same class and equal properties.
    fn eq_tag(&self, other: &dyn Tag) -> bool;
}

/// `TagWithType`: a tag with a type (`@param`, `@var`, `@return`, ...).
pub trait TagWithType: Tag {
    /// `getType()`.
    fn get_type(&self) -> Option<&Type>;
}

impl Clone for Box<dyn Tag> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}

impl PartialEq for dyn Tag {
    fn eq(&self, other: &Self) -> bool {
        self.eq_tag(other)
    }
}

impl dyn Tag {
    /// `$tag instanceof T`: the tag as a `T`.
    #[must_use]
    pub fn downcast_ref<T: Tag>(&self) -> Option<&T> {
        self.as_any().downcast_ref()
    }

    /// `render($formatter)`: the tag through the formatter (a
    /// `PassthroughFormatter` by default).
    pub fn render(&self, formatter: Option<&dyn Formatter>) -> String {
        formatter.unwrap_or(&PassthroughFormatter).format(self)
    }
}

/// `$type . ($description !== '' ? ' ' . $description : '')`, the
/// `__toString()` of `TagWithType` and of many tags: `first`, then the
/// rendered description after a space when both are not empty.
pub(crate) fn text_and_description(
    f: &mut fmt::Formatter<'_>,
    first: &str,
    description: Option<&Description>,
) -> fmt::Result {
    let description = render_description(description)?;
    f.write_str(first)?;
    if !description.is_empty() {
        if !first.is_empty() {
            f.write_str(" ")?;
        }
        f.write_str(&description)?;
    }
    Ok(())
}

/// `$this->description ? $this->description->render() : ''`.
pub(crate) fn render_description(description: Option<&Description>) -> Result<String, fmt::Error> {
    description.map_or_else(
        || Ok(String::new()),
        |d| d.render(None).map_err(|_| fmt::Error),
    )
}

/// The `Tag` methods that every tag type implements the same way.
macro_rules! tag_boilerplate {
    () => {
        fn as_any(&self) -> &dyn ::std::any::Any {
            self
        }

        fn clone_box(&self) -> Box<dyn $crate::doc_block::tag::Tag> {
            Box::new(self.clone())
        }

        fn eq_tag(&self, other: &dyn $crate::doc_block::tag::Tag) -> bool {
            other.as_any().downcast_ref::<Self>() == Some(self)
        }
    };
}

pub(crate) use tag_boilerplate;
