//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/StandardTagFactoryTest.php
//!
//! The Mockery doubles of `DescriptionFactory` and `FqsenResolver` are the
//! real classes: they answer what the mocks were told to answer. The
//! classes of `tests/unit/Assets` are test doubles here.

#![expect(
    clippy::disallowed_types,
    reason = "services are shared `Arc`s; the tests compare them by identity"
)]

use std::any::Any;
use std::fmt;
use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_phpdocumentor_reflection_docblock::doc_block::standard_tag_factory::{
    CreateArguments, HandlerFactory, StandardTagFactory, TagHandler,
};
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag_factory::TagFactory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::factory::Factory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::formatter::{
    Formatter, PassthroughFormatter,
};
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::{
    Author, Deprecated, Extends_, Generic, Implements_, Method, Mixin, Param, Property,
    PropertyRead, PropertyWrite, Return_, See, Template, TemplateCovariant, Throws, Var_,
};
use php2rs_phpdocumentor_reflection_docblock::exception::is_invalid_argument;
use php2rs_phpdocumentor_type_resolver::FqsenResolver;
use rstest::rstest;

use crate::common::{context, description, downcast, tag_factory};

const PASSTHROUGH_FORMATTER: &str =
    "phpDocumentor\\Reflection\\DocBlock\\Tags\\Formatter\\PassthroughFormatter";
const FORMATTER: &str = "phpDocumentor\\Reflection\\DocBlock\\Tags\\Formatter";
const CUSTOM_SERVICE_CLASS: &str = "phpDocumentor\\Reflection\\Assets\\CustomServiceClass";

/// `Author::class` as a handler.
fn author_handler() -> TagHandler {
    TagHandler::class(|a| Ok(Author::create(a.body)?.map(|tag| Box::new(tag) as Box<dyn Tag>)))
}

/// `Generic::class` as a handler.
fn generic_handler() -> TagHandler {
    TagHandler::class(|a| {
        Ok(Some(Box::new(Generic::create(
            a.body,
            a.name,
            Some(a.descriptions),
            Some(a.context),
        )?)))
    })
}

/// A test double that keeps what its `create()` was given (the `Assets`
/// classes `CustomParam`, `CustomServiceClass` and
/// `CustomServiceInterface`).
#[derive(Debug, Clone, PartialEq)]
struct Spy {
    my_param: Option<Value>,
    /// The address of the formatter service.
    formatter: Option<usize>,
}

impl fmt::Display for Spy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("spy")
    }
}

impl Tag for Spy {
    fn get_name(&self) -> &'static str {
        "spy"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn clone_box(&self) -> Box<dyn Tag> {
        Box::new(self.clone())
    }

    fn eq_tag(&self, other: &dyn Tag) -> bool {
        other.downcast_ref::<Self>() == Some(self)
    }
}

/// `Assets\CustomTagFactory`: keeps the `CustomServiceClass` service it
/// was given.
#[derive(Default)]
struct CustomTagFactory {
    class: Mutex<Option<Arc<Spy>>>,
}

impl HandlerFactory for CustomTagFactory {
    fn create(&self, arguments: &CreateArguments<'_>) -> Result<Box<dyn Tag>, Thrown> {
        if let Ok(mut class) = self.class.lock() {
            *class = arguments.service::<Spy>(CUSTOM_SERVICE_CLASS);
        }
        Ok(Box::new(Generic::new("custom", None)?))
    }
}

#[test]
fn testCreatingAGenericTag() {
    let expected_tag_name = "unknown-tag";
    let expected_description = description("This is a description");
    let context = context();

    let tag_factory = StandardTagFactory::create_instance(FqsenResolver::new());

    let tag = tag_factory
        .create(
            &format!("@{expected_tag_name} This is a description"),
            Some(&context),
        )
        .unwrap();

    let tag = downcast::<Generic>(tag.as_ref());
    assert_eq!(expected_tag_name, tag.get_name());
    assert_eq!(Some(&expected_description), Tag::get_description(tag));
}

#[test]
fn testCreatingAGenericTagWithDescriptionText() {
    let expected_tag_name = "unknown-tag";
    let expected_description_text = " foo Bar 123 ";
    let context = context();

    let tag_factory = tag_factory();

    let tag = tag_factory
        .create(
            &format!("@{expected_tag_name}{expected_description_text}"),
            Some(&context),
        )
        .unwrap();

    downcast::<Generic>(tag.as_ref());
    assert_eq!("foo Bar 123", tag.to_string());
}

#[test]
fn testCreatingASpecificTag() {
    let context = context();
    let tag_factory = tag_factory();

    let tag = tag_factory
        .create("@author Mike van Riel <me@mikevanriel.com>", Some(&context))
        .unwrap();

    downcast::<Author>(tag.as_ref());
    assert_eq!("author", tag.get_name());
}

#[test]
fn testAnEmptyContextIsCreatedIfNoneIsProvided() {
    let fqsen = "\\Tag";
    let tag_factory = tag_factory();

    let tag = tag_factory.create("@see Tag", None).unwrap();

    let tag = downcast::<See>(tag.as_ref());
    assert_eq!(fqsen, tag.get_reference().to_string());
}

#[test]
fn testPassingYourOwnSetOfTagHandlers() {
    let context = context();
    let mut tag_factory = tag_factory();
    tag_factory
        .register_tag_handler("user", author_handler())
        .unwrap();

    let tag = tag_factory
        .create("@user Mike van Riel <me@mikevanriel.com>", Some(&context))
        .unwrap();

    downcast::<Author>(tag.as_ref());
    assert_eq!("author", tag.get_name());
}

#[test]
fn testPassingYourOwnSetOfTagHandlersWithGermanChars() {
    let mut tag_factory = tag_factory();
    let context = context();

    tag_factory
        .register_tag_handler("my-täg", author_handler())
        .unwrap();

    let tag = tag_factory
        .create("@my-täg foo bar ", Some(&context))
        .unwrap();

    downcast::<Author>(tag.as_ref());
    assert_eq!("author", tag.get_name());
    assert_eq!("foo bar", tag.to_string());
}

#[test]
fn testPassingYourOwnSetOfTagHandlersWithoutComment() {
    let mut tag_factory = tag_factory();
    let context = context();

    tag_factory
        .register_tag_handler("my-täg", author_handler())
        .unwrap();
    let tag = tag_factory.create("@my-täg", Some(&context)).unwrap();

    downcast::<Author>(tag.as_ref());
    assert_eq!("author", tag.get_name());
}

#[test]
fn testTagWithHandlerObject() {
    let custom_factory = Arc::new(CustomTagFactory::default());
    let injected_class = Arc::new(Spy {
        my_param: None,
        formatter: None,
    });

    let mut tag_factory = tag_factory();
    tag_factory.add_service(injected_class.clone(), CUSTOM_SERVICE_CLASS);
    tag_factory
        .register_tag_handler("param", TagHandler::Factory(custom_factory.clone()))
        .unwrap();
    let tag = tag_factory.create("@param foo", None).unwrap();

    assert_eq!("custom", tag.get_name());
    assert!(Arc::ptr_eq(
        &injected_class,
        custom_factory.class.lock().unwrap().as_ref().unwrap()
    ));
}

#[test]
fn testPassingYourOwnSetOfTagHandlersWithEmptyComment() {
    let context = context();
    let tag_factory = tag_factory();

    let error = tag_factory.create("@my-täg ", Some(&context)).unwrap_err();

    assert_eq!("InvalidArgumentException", error.class);
    assert_eq!(
        "The tag \"@my-täg \" does not seem to be wellformed, please check it for errors",
        error.message.to_string_lossy()
    );
}

#[test]
fn testExceptionIsThrownIfProvidedTagIsNotWellformed() {
    let tag_factory = tag_factory();
    let error = tag_factory.create("@user[myuser", None).unwrap_err();

    assert_eq!("InvalidArgumentException", error.class);
    assert_eq!(
        "The tag \"@user[myuser\" does not seem to be wellformed, please check it for errors",
        error.message.to_string_lossy()
    );
}

#[test]
fn testAddParameterToServiceLocator() {
    let mut tag_factory = tag_factory();
    // `CustomParam::create($body, $fqsenResolver, $myParam)`; the resolver
    // is always given (it is a value here, with no identity to compare).
    tag_factory
        .register_tag_handler(
            "spy",
            TagHandler::class(|a| {
                Ok(Some(Box::new(Spy {
                    my_param: a.parameter("myParam").cloned(),
                    formatter: None,
                })))
            }),
        )
        .unwrap();

    tag_factory.add_parameter("myParam", Value::from("myValue"));
    let spy = tag_factory.create("@spy", None).unwrap();

    let spy = downcast::<Spy>(spy.as_ref());
    assert_eq!(Some(Value::from("myValue")), spy.my_param);
}

/// `CustomServiceClass` / `CustomServiceInterface`: `create($body,
/// ?Formatter $formatter)` with the service added under `alias`.
fn formatter_spy(alias: &'static str) -> TagHandler {
    TagHandler::class(move |a| {
        let formatter = a.service::<PassthroughFormatter>(alias);
        Ok(Some(Box::new(Spy {
            my_param: None,
            formatter: formatter
                .as_ref()
                .map(|formatter| Arc::as_ptr(formatter) as usize),
        })))
    })
}

#[test]
fn testAddServiceToServiceLocator() {
    let service = Arc::new(PassthroughFormatter);

    let mut tag_factory = tag_factory();
    tag_factory.add_service(service.clone(), PASSTHROUGH_FORMATTER);
    tag_factory
        .register_tag_handler("spy", formatter_spy(PASSTHROUGH_FORMATTER))
        .unwrap();

    let spy = tag_factory.create("@spy", None).unwrap();

    let spy = downcast::<Spy>(spy.as_ref());
    assert_eq!(Some(Arc::as_ptr(&service) as usize), spy.formatter);
}

#[test]
fn testInjectConcreteServiceForInterfaceToServiceLocator() {
    let interface_name = FORMATTER;
    let service = Arc::new(PassthroughFormatter);

    let mut tag_factory = tag_factory();
    tag_factory.add_service(service.clone(), interface_name);
    tag_factory
        .register_tag_handler("spy", formatter_spy(FORMATTER))
        .unwrap();

    let spy = tag_factory.create("@spy", None).unwrap();

    let spy = downcast::<Spy>(spy.as_ref());
    assert_eq!(Some(Arc::as_ptr(&service) as usize), spy.formatter);
    // The service is used as the interface.
    let _: &dyn Formatter = service.as_ref();
}

#[test]
fn testRegisteringAHandlerForANewTag() {
    let mut tag_factory = tag_factory();

    tag_factory
        .register_tag_handler("my-tag", author_handler())
        .unwrap();

    // Assert by trying to create one
    let tag = tag_factory
        .create("@my-tag Mike van Riel <me@mikevanriel.com>", None)
        .unwrap();
    downcast::<Author>(tag.as_ref());
}

#[test]
fn testHandlerRegistrationFailsIfProvidedTagNameIsNamespaceButNotFullyQualified() {
    let mut tag_factory = tag_factory();
    let error = tag_factory
        .register_tag_handler("Name\\Spaced\\Tag", author_handler())
        .unwrap_err();
    assert!(is_invalid_argument(&error));
}

#[test]
fn testReturnTagIsMappedCorrectly() {
    let context = context();

    let tag_factory = tag_factory();

    let tag = tag_factory
        .create("@deprecated mixed test", Some(&context))
        .unwrap();

    downcast::<Deprecated>(tag.as_ref());
    assert_eq!("deprecated", tag.get_name());
}

/// The rendered result adds a space, because the tags are not rendered
/// properly.
#[rstest]
#[case::tag_without_body("@tag", "tag", "@tag")]
#[case::tag_specialization("@tag:some-spec body", "tag:some-spec", "@tag:some-spec body")]
#[case::tag_specialization_followed_by_parenthesis(
    "@tag:some-spec(body)",
    "tag:some-spec",
    "@tag:some-spec (body)"
)]
#[case::tag_with_textual_description("@tag some text", "tag", "@tag some text")]
#[case::tag_body_starting_with_square_brackets_is_allowed(
    "@tag [is valid]",
    "tag",
    "@tag [is valid]"
)]
#[case::tag_body_starting_with_curly_brackets_is_allowed(
    "@tag {is valid}",
    "tag",
    "@tag {is valid}"
)]
#[case::tag_name_followed_by_curly_brackets_directly_is_allowed(
    "@tag{is valid}",
    "tag",
    "@tag {is valid}"
)]
#[case::parenthesis_directly_following_a_tag_name_is_valid(
    "@tag(is valid)",
    "tag",
    "@tag (is valid)"
)]
#[case::full_qualified_class_name_following_a_tag_name_is_valid(
    "@tag \\InvalidArgumentException",
    "tag",
    "@tag \\InvalidArgumentException"
)]
fn testValidFormattedTags(#[case] input: &str, #[case] tag_name: &str, #[case] render: &str) {
    let mut tag_factory = tag_factory();
    tag_factory
        .register_tag_handler("tag", generic_handler())
        .unwrap();
    let tag = tag_factory.create(input, None).unwrap();

    assert_eq!(
        (tag_name, render.to_owned()),
        (tag.get_name(), tag.render(None))
    );
}

#[rstest]
#[case::square_brackets("@tag[invalid]")]
#[case::at_sign("@tag@invalid")]
fn testInValidFormattedTags(#[case] input: &str) {
    let mut tag_factory = tag_factory();
    tag_factory
        .register_tag_handler("tag", generic_handler())
        .unwrap();
    let error = tag_factory.create(input, None).unwrap_err();
    assert!(is_invalid_argument(&error));
}

fn is<T: Tag>(tag: &dyn Tag) -> bool {
    tag.downcast_ref::<T>().is_some()
}

#[rstest]
#[case::mixin("@mixin Foo", is::<Mixin>)]
#[case::method("@method string do()", is::<Method>)]
#[case::param("@param Foo $bar", is::<Param>)]
#[case::property_read("@property-read Foo $bar", is::<PropertyRead>)]
#[case::property("@property Foo $bar", is::<Property>)]
#[case::property_write("@property-write Foo $bar", is::<PropertyWrite>)]
#[case::return_("@return string", is::<Return_>)]
#[case::throws("@throws Throwable", is::<Throws>)]
#[case::var("@var string $var", is::<Var_>)]
#[case::template("@template T", is::<Template>)]
#[case::template_covariant("@template-covariant T", is::<TemplateCovariant>)]
#[case::extends("@extends Foo<Bar>", is::<Extends_>)]
#[case::implements("@implements Foo<Bar>", is::<Implements_>)]
fn testCreateWithTagWithTypes(#[case] input: &str, #[case] expected_class: fn(&dyn Tag) -> bool) {
    let tag_factory = tag_factory();
    let tag = tag_factory.create(input, None).unwrap();

    assert!(expected_class(tag.as_ref()), "{tag:?}");
}
