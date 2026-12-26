//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/SeeTest.php
//!
//! PHP mocks the description factory and the resolver; here they are
//! real ones, which give the same results for these inputs.

use php2rs_phpdocumentor_reflection_docblock::doc_block::description_factory::DescriptionFactory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::See;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::reference::{Reference, Url};
use php2rs_phpdocumentor_reflection_docblock::exception::is_invalid_argument;
use php2rs_phpdocumentor_type_resolver::FqsenResolver;

use crate::common::{RenderedOutput, context, description, fqsen, tag_factory};

fn fqsen_ref(name: &str) -> Reference {
    Reference::Fqsen(fqsen(name))
}

#[test]
fn testIfCorrectTagNameIsReturned() {
    let fixture = See::new(fqsen_ref("\\DateTime"), Some(description("Description")));
    assert_eq!("see", fixture.get_name());
}

#[test]
fn testIfTagCanBeRenderedUsingDefaultFormatter() {
    let fixture = See::new(fqsen_ref("\\DateTime"), Some(description("Description")));
    assert_eq!(
        "@see \\DateTime Description",
        (&fixture as &dyn Tag).render(None)
    );
}

#[test]
fn testIfTagCanBeRenderedUsingSpecificFormatter() {
    let fixture = See::new(fqsen_ref("\\DateTime"), Some(description("Description")));
    assert_eq!(
        "Rendered output",
        (&fixture as &dyn Tag).render(Some(&RenderedOutput))
    );
}

#[test]
fn testHasReferenceToFqsen() {
    let expected = fqsen_ref("\\DateTime");
    let fixture = See::new(expected.clone(), None);
    assert_eq!(&expected, fixture.get_reference());
}

#[test]
fn testHasDescription() {
    let expected = description("Description");
    let fixture = See::new(fqsen_ref("\\DateTime"), Some(expected.clone()));
    assert_eq!(Some(&expected), fixture.get_description());
}

#[test]
fn testStringRepresentationIsReturned() {
    let fixture = See::new(
        fqsen_ref("\\DateTime::format()"),
        Some(description("Description")),
    );
    assert_eq!("\\DateTime::format() Description", fixture.to_string());
}

#[test]
fn testStringRepresentationIsReturnedWithoutDescription() {
    let fixture = See::new(fqsen_ref("\\DateTime::format()"), None);
    assert_eq!("\\DateTime::format()", fixture.to_string());
    // ---
    let fixture = See::new(fqsen_ref("\\DateTime::format()"), Some(description("")));
    assert_eq!("\\DateTime::format()", fixture.to_string());
}

#[test]
fn testFactoryMethod() {
    let tags = tag_factory();
    let description_factory = DescriptionFactory::new(&tags);
    let context = context();
    let fixture = See::create(
        "DateTime My Description",
        Some(&FqsenResolver::new()),
        Some(&description_factory),
        Some(&context),
    )
    .unwrap();
    assert_eq!("\\DateTime My Description", fixture.to_string());
    assert_eq!(&fqsen_ref("\\DateTime"), fixture.get_reference());
    assert_eq!(
        Some(&description("My Description")),
        fixture.get_description()
    );
}

#[test]
fn testFactoryMethodWithNonClassFQSEN() {
    let tags = tag_factory();
    let description_factory = DescriptionFactory::new(&tags);
    let context = context();
    let fixture = See::create(
        "DateTime::createFromFormat() My Description",
        Some(&FqsenResolver::new()),
        Some(&description_factory),
        Some(&context),
    )
    .unwrap();
    assert_eq!(
        "\\DateTime::createFromFormat() My Description",
        fixture.to_string()
    );
    assert_eq!(
        &fqsen_ref("\\DateTime::createFromFormat()"),
        fixture.get_reference()
    );
    assert_eq!(
        Some(&description("My Description")),
        fixture.get_description()
    );
}

#[test]
fn testFactoryMethodWithUrl() {
    let tags = tag_factory();
    let description_factory = DescriptionFactory::new(&tags);
    let context = context();
    let fixture = See::create(
        "https://test.org My Description",
        Some(&FqsenResolver::new()),
        Some(&description_factory),
        Some(&context),
    )
    .unwrap();
    assert_eq!("https://test.org My Description", fixture.to_string());
    assert_eq!(
        &Reference::Url(Url::new("https://test.org").unwrap()),
        fixture.get_reference()
    );
    assert_eq!(
        Some(&description("My Description")),
        fixture.get_description()
    );
}

#[test]
fn testFactoryMethodWithoutUrl() {
    let tags = tag_factory();
    let description_factory = DescriptionFactory::new(&tags);
    let fixture = See::create(
        "Foo My Description ",
        Some(&FqsenResolver::new()),
        Some(&description_factory),
        Some(&context()),
    )
    .unwrap();
    assert_eq!("\\Foo My Description ", fixture.to_string());
    assert_eq!(&fqsen_ref("\\Foo"), fixture.get_reference());
    assert_eq!(
        "My Description ",
        fixture.get_description().unwrap().to_string()
    );
}

#[test]
fn testFactoryMethodFailsIfBodyIsNotEmpty() {
    let error = See::create("", None, None, None).unwrap_err();
    assert!(is_invalid_argument(&error));
}

#[test]
fn testFactoryMethodFailsIfResolverIsNull() {
    let error = See::create("body", None, None, None).unwrap_err();
    assert!(is_invalid_argument(&error));
}

#[test]
fn testFactoryMethodFailsIfDescriptionFactoryIsNull() {
    let error = See::create("body", Some(&FqsenResolver::new()), None, None).unwrap_err();
    assert!(is_invalid_argument(&error));
}
