//! Port of `DocBlock\StandardTagFactory`: makes a tag from a tag line with
//! the handler registered for the tag's name.
//!
//! PHP calls a handler class's static `create()` with arguments that it
//! finds by reflection: by type (a service) or by name (`body`, `name`,
//! `tagLine`, a parameter). Here a handler is a function of
//! [`CreateArguments`], which holds the same values.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/StandardTagFactory.php

#![expect(
    clippy::disallowed_types,
    reason = "PHP shares services and handler objects between tags; tests compare them by identity"
)]

use std::any::Any;
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, LazyLock};

use php2rs_compatibility_tools::regex::Pcre;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_phpdocumentor_type_resolver::{Context, FqsenResolver, TypeResolver};

use crate::assert;
use crate::doc_block::description_factory::DescriptionFactory;
use crate::doc_block::tag::Tag;
use crate::doc_block::tag_factory::TagFactory;
use crate::doc_block::tags::factory::{
    AbstractPHPStanFactory, ExtendsFactory, Factory, ImplementsFactory, MethodFactory,
    MixinFactory, PHPStanFactory, ParamFactory, PropertyFactory, PropertyReadFactory,
    PropertyWriteFactory, ReturnFactory, TemplateCovariantFactory, TemplateFactory, ThrowsFactory,
    VarFactory,
};
use crate::doc_block::tags::{
    Author, Covers, Deprecated, Generic, InvalidTag, Link, See, Since, Source, Uses, Version,
};
use crate::exception::{invalid_argument, is_invalid_argument};
use crate::utils::{captures, pattern, trim};

/// `StandardTagFactory::REGEX_TAGNAME`.
pub const REGEX_TAGNAME: &str = r"[\w\-\_\\:]+";

static TAG_PARTS: LazyLock<Pcre> = LazyLock::new(|| {
    pattern(&format!(
        r"/^@({REGEX_TAGNAME})((?:[\s\(\{{])\s*([^\s].*)|$)/us"
    ))
});

/// The values a tag handler is called with.
pub struct CreateArguments<'a> {
    /// `$body`: the tag line after the name, trimmed.
    pub body: &'a str,
    /// `$name`: the tag name, without `@`.
    pub name: &'a str,
    /// `$tagLine`: `@name body`.
    pub tag_line: &'a str,
    /// The type context.
    pub context: &'a Context,
    /// The `DescriptionFactory` service.
    pub descriptions: &'a DescriptionFactory<'a>,
    /// The `FqsenResolver` service.
    pub fqsen_resolver: &'a FqsenResolver,
    /// The `TypeResolver` service.
    pub type_resolver: &'a TypeResolver,
    services: &'a HashMap<String, Arc<dyn Any + Send + Sync>>,
    parameters: &'a HashMap<String, Value>,
}

impl CreateArguments<'_> {
    /// The service added under `alias`, if it is a `T`.
    #[must_use]
    pub fn service<T: Any + Send + Sync>(&self, alias: &str) -> Option<Arc<T>> {
        self.services
            .get(alias)
            .cloned()
            .and_then(|service| service.downcast().ok())
    }

    /// The parameter added under `name`.
    #[must_use]
    pub fn parameter(&self, name: &str) -> Option<&Value> {
        self.parameters.get(name)
    }
}

/// A tag class's `create()`: `None` is a tag that could not be made.
pub type TagConstructor =
    Arc<dyn Fn(&CreateArguments<'_>) -> Result<Option<Box<dyn Tag>>, Thrown> + Send + Sync>;

/// A handler object: a `Tags\Factory\Factory` instance.
pub trait HandlerFactory: Send + Sync {
    /// `create($tagLine, $context, ...)`.
    ///
    /// # Errors
    ///
    /// The factory's errors.
    fn create(&self, arguments: &CreateArguments<'_>) -> Result<Box<dyn Tag>, Thrown>;
}

impl HandlerFactory for AbstractPHPStanFactory {
    fn create(&self, arguments: &CreateArguments<'_>) -> Result<Box<dyn Tag>, Thrown> {
        Self::create(
            self,
            arguments.tag_line,
            Some(arguments.context),
            arguments.descriptions,
        )
    }
}

/// A tag handler: a tag class or a factory object.
#[derive(Clone)]
pub enum TagHandler {
    /// A class name: its `create()`.
    Class(TagConstructor),
    /// A `Factory` object.
    Factory(Arc<dyn HandlerFactory>),
}

impl TagHandler {
    /// A handler from a tag type's `create()`.
    pub fn class<F>(create: F) -> Self
    where
        F: Fn(&CreateArguments<'_>) -> Result<Option<Box<dyn Tag>>, Thrown> + Send + Sync + 'static,
    {
        Self::Class(Arc::new(create))
    }
}

impl fmt::Debug for TagHandler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Class(_) => "TagHandler::Class",
            Self::Factory(_) => "TagHandler::Factory",
        })
    }
}

fn boxed<T: Tag>(tag: T) -> Box<dyn Tag> {
    Box::new(tag)
}

/// The handlers of the tags that PHP maps by class name.
fn default_handlers() -> Vec<(&'static str, TagHandler)> {
    vec![
        (
            "author",
            TagHandler::class(|a| Ok(Author::create(a.body)?.map(boxed))),
        ),
        (
            "covers",
            TagHandler::class(|a| {
                Ok(Some(boxed(Covers::create(
                    a.body,
                    Some(a.descriptions),
                    Some(a.fqsen_resolver),
                    Some(a.context),
                )?)))
            }),
        ),
        (
            "deprecated",
            TagHandler::class(|a| {
                Ok(Some(boxed(Deprecated::create(
                    Some(a.body),
                    Some(a.descriptions),
                    Some(a.context),
                )?)))
            }),
        ),
        (
            "link",
            TagHandler::class(|a| {
                Ok(Some(boxed(Link::create(
                    a.body,
                    Some(a.descriptions),
                    Some(a.context),
                )?)))
            }),
        ),
        (
            "see",
            TagHandler::class(|a| {
                Ok(Some(boxed(See::create(
                    a.body,
                    Some(a.fqsen_resolver),
                    Some(a.descriptions),
                    Some(a.context),
                )?)))
            }),
        ),
        (
            "since",
            TagHandler::class(|a| {
                Ok(Since::create(Some(a.body), Some(a.descriptions), Some(a.context))?.map(boxed))
            }),
        ),
        (
            "source",
            TagHandler::class(|a| {
                Ok(Some(boxed(Source::create(
                    a.body,
                    Some(a.descriptions),
                    Some(a.context),
                )?)))
            }),
        ),
        (
            "uses",
            TagHandler::class(|a| {
                Ok(Some(boxed(Uses::create(
                    a.body,
                    Some(a.fqsen_resolver),
                    Some(a.descriptions),
                    Some(a.context),
                )?)))
            }),
        ),
        (
            "version",
            TagHandler::class(|a| {
                Ok(
                    Version::create(Some(a.body), Some(a.descriptions), Some(a.context))?
                        .map(boxed),
                )
            }),
        ),
    ]
}

/// `Generic::class`, the handler of a tag without one.
fn generic(arguments: &CreateArguments<'_>) -> Result<Option<Box<dyn Tag>>, Thrown> {
    Ok(Some(boxed(Generic::create(
        arguments.body,
        arguments.name,
        Some(arguments.descriptions),
        Some(arguments.context),
    )?)))
}

/// `DocBlock\StandardTagFactory`: makes a tag from a tag line with the handler
/// registered for the tag's name.
pub struct StandardTagFactory {
    tag_handler_mappings: HashMap<String, TagHandler>,
    fqsen_resolver: FqsenResolver,
    type_resolver: TypeResolver,
    services: HashMap<String, Arc<dyn Any + Send + Sync>>,
    parameters: HashMap<String, Value>,
}

impl fmt::Debug for StandardTagFactory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StandardTagFactory")
            .field(
                "tag_handler_mappings",
                &self.tag_handler_mappings.keys().collect::<Vec<_>>(),
            )
            .finish_non_exhaustive()
    }
}

impl StandardTagFactory {
    /// `StandardTagFactory::createInstance($fqsenResolver)`: the default
    /// handlers, and the phpstan/phpdoc-parser factories for the typed
    /// tags.
    #[must_use]
    pub fn create_instance(fqsen_resolver: FqsenResolver) -> Self {
        let type_resolver = TypeResolver::new(Some(fqsen_resolver));
        let factories: Vec<Box<dyn PHPStanFactory>> = vec![
            Box::new(ParamFactory::new(type_resolver.clone())),
            Box::new(VarFactory::new(type_resolver.clone())),
            Box::new(ReturnFactory::new(type_resolver.clone())),
            Box::new(PropertyFactory::new(type_resolver.clone())),
            Box::new(PropertyReadFactory::new(type_resolver.clone())),
            Box::new(PropertyWriteFactory::new(type_resolver.clone())),
            Box::new(MethodFactory::new(type_resolver.clone())),
            Box::new(MixinFactory::new(type_resolver.clone())),
            Box::new(ImplementsFactory::new(type_resolver.clone())),
            Box::new(ExtendsFactory::new(type_resolver.clone())),
            Box::new(TemplateFactory::new(type_resolver.clone())),
            Box::new(TemplateCovariantFactory::new(type_resolver.clone())),
            Box::new(ThrowsFactory::new(type_resolver.clone())),
        ];
        let phpstan_tag_factory =
            TagHandler::Factory(Arc::new(AbstractPHPStanFactory::new(factories)));
        let mut tag_handler_mappings: HashMap<String, TagHandler> = default_handlers()
            .into_iter()
            .map(|(name, handler)| (name.to_owned(), handler))
            .collect();
        for name in [
            "param",
            "var",
            "return",
            "property",
            "property-read",
            "property-write",
            "method",
            "mixin",
            "extends",
            "implements",
            "template",
            "template-covariant",
            "template-extends",
            "template-implements",
            "throws",
        ] {
            tag_handler_mappings.insert(name.to_owned(), phpstan_tag_factory.clone());
        }
        Self {
            tag_handler_mappings,
            fqsen_resolver,
            type_resolver,
            services: HashMap::new(),
            parameters: HashMap::new(),
        }
    }

    /// `extractTagParts($tagLine)`: the name and the (untrimmed) body.
    fn extract_tag_parts(tag_line: &str) -> Result<(String, String), Thrown> {
        let Some(matches) = captures(&TAG_PARTS, tag_line) else {
            return Err(invalid_argument(format!(
                "The tag \"{tag_line}\" does not seem to be wellformed, please check it for errors"
            )));
        };
        let part = |i: usize| matches.get(i).copied().flatten().unwrap_or("").to_owned();
        Ok((part(1), part(2)))
    }

    /// `createTag($body, $name, $context)`.
    fn create_tag(
        &self,
        body: &str,
        name: &str,
        context: &Context,
    ) -> Result<Box<dyn Tag>, Thrown> {
        let tag_line = format!("@{name} {body}");
        let descriptions = DescriptionFactory::new(self);
        let arguments = CreateArguments {
            body,
            name,
            tag_line: &tag_line,
            context,
            descriptions: &descriptions,
            fqsen_resolver: &self.fqsen_resolver,
            type_resolver: &self.type_resolver,
            services: &self.services,
            parameters: &self.parameters,
        };
        let result = match self.tag_handler_mappings.get(name) {
            Some(TagHandler::Class(create)) => create(&arguments),
            Some(TagHandler::Factory(factory)) => factory.create(&arguments).map(Some),
            None => generic(&arguments),
        };
        match result {
            Ok(Some(tag)) => Ok(tag),
            Ok(None) => Ok(Box::new(InvalidTag::create(body, name))),
            Err(e) if is_invalid_argument(&e) => {
                Ok(Box::new(InvalidTag::create(body, name).with_error(e)))
            }
            Err(e) => Err(e),
        }
    }
}

impl Factory for StandardTagFactory {
    fn create(&self, tag_line: &str, context: Option<&Context>) -> Result<Box<dyn Tag>, Thrown> {
        let default_context = Context::new("", Vec::new());
        let context = context.unwrap_or(&default_context);
        let (tag_name, tag_body) = Self::extract_tag_parts(tag_line)?;
        self.create_tag(trim(&tag_body), &tag_name, context)
    }
}

impl TagFactory for StandardTagFactory {
    fn add_parameter(&mut self, name: &str, value: Value) {
        self.parameters.insert(name.to_owned(), value);
    }

    fn add_service(&mut self, service: Arc<dyn Any + Send + Sync>, alias: &str) {
        self.services.insert(alias.to_owned(), service);
    }

    fn register_tag_handler(&mut self, tag_name: &str, handler: TagHandler) -> Result<(), Thrown> {
        assert::string_not_empty(tag_name)?;
        if tag_name.contains('\\') && !tag_name.starts_with('\\') {
            return Err(invalid_argument(
                "A namespaced tag must have a leading backslash as it must be fully qualified",
            ));
        }
        self.tag_handler_mappings
            .insert(tag_name.to_owned(), handler);
        Ok(())
    }
}
