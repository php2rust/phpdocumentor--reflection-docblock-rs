//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/UsesTest.php
//!
//! PHP mocks the description factory and the resolver; here they are
//! real ones, which give the same results for these inputs.

use php2rs_phpdocumentor_reflection_docblock::doc_block::description_factory::DescriptionFactory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Uses;
use php2rs_phpdocumentor_reflection_docblock::exception::is_invalid_argument;
use php2rs_phpdocumentor_type_resolver::FqsenResolver;

use crate::common::{RenderedOutput, context, description, fqsen, tag_factory};

#[test]
fn testIfCorrectTagNameIsReturned() {
    let fixture = Uses::new(fqsen("\\DateTime"), Some(description("Description")));
    assert_eq!("uses", fixture.get_name());
}

#[test]
fn testIfTagCanBeRenderedUsingDefaultFormatter() {
    let fixture = Uses::new(fqsen("\\DateTime"), Some(description("Description")));
    assert_eq!(
        "@uses \\DateTime Description",
        (&fixture as &dyn Tag).render(None)
    );
}

#[test]
fn testIfTagCanBeRenderedUsingSpecificFormatter() {
    let fixture = Uses::new(fqsen("\\DateTime"), Some(description("Description")));
    assert_eq!(
        "Rendered output",
        (&fixture as &dyn Tag).render(Some(&RenderedOutput))
    );
}

#[test]
fn testHasReferenceToFqsen() {
    let expected = fqsen("\\DateTime");
    let fixture = Uses::new(expected.clone(), None);
    assert_eq!(&expected, fixture.get_reference());
}

#[test]
fn testHasDescription() {
    let expected = description("Description");
    let fixture = Uses::new(fqsen("\\DateTime"), Some(expected.clone()));
    assert_eq!(Some(&expected), fixture.get_description());
}

#[test]
fn testStringRepresentationIsReturned() {
    let fixture = Uses::new(fqsen("\\DateTime"), Some(description("Description")));
    assert_eq!("\\DateTime Description", fixture.to_string());
}

#[test]
fn testStringRepresentationIsReturnedWithoutDescription() {
    let fixture = Uses::new(fqsen("\\"), None);
    assert_eq!("\\", fixture.to_string());
    // ---
    let fixture = Uses::new(fqsen("\\DateTime"), None);
    assert_eq!("\\DateTime", fixture.to_string());
    // ---
    let fixture = Uses::new(fqsen("\\DateTime"), Some(description("")));
    assert_eq!("\\DateTime", fixture.to_string());
}

#[test]
fn testFactoryMethod() {
    let tags = tag_factory();
    let description_factory = DescriptionFactory::new(&tags);
    let context = context();
    let fixture = Uses::create(
        "DateTime My Description",
        Some(&FqsenResolver::new()),
        Some(&description_factory),
        Some(&context),
    )
    .unwrap();
    assert_eq!("\\DateTime My Description", fixture.to_string());
    assert_eq!(&fqsen("\\DateTime"), fixture.get_reference());
    assert_eq!(
        Some(&description("My Description")),
        fixture.get_description()
    );
}

#[test]
fn testFactoryMethodWithoutSpaceBeforeClass() {
    let tags = tag_factory();
    let description_factory = DescriptionFactory::new(&tags);
    let fixture = Uses::create(
        "Foo My Description ",
        Some(&FqsenResolver::new()),
        Some(&description_factory),
        Some(&context()),
    )
    .unwrap();
    assert_eq!("\\Foo My Description ", fixture.to_string());
    assert_eq!("\\Foo", fixture.get_reference().to_string());
    assert_eq!(
        "My Description ",
        fixture.get_description().unwrap().to_string()
    );
}

#[test]
fn testFactoryMethodWithSpaceBeforeClass() {
    let tags = tag_factory();
    let description_factory = DescriptionFactory::new(&tags);
    let fixture = Uses::create(
        " Foo My Description ",
        Some(&FqsenResolver::new()),
        Some(&description_factory),
        Some(&context()),
    )
    .unwrap();
    assert_eq!("\\ Foo My Description ", fixture.to_string());
    assert_eq!("\\", fixture.get_reference().to_string());
    assert_eq!(
        "Foo My Description ",
        fixture.get_description().unwrap().to_string()
    );
}

#[test]
fn testFactoryMethodFailsIfBodyIsNotEmpty() {
    let error = Uses::create("", None, None, None).unwrap_err();
    assert!(is_invalid_argument(&error));
}

#[test]
fn testFactoryMethodFailsIfResolverIsNull() {
    let error = Uses::create("body", None, None, None).unwrap_err();
    assert!(is_invalid_argument(&error));
}

#[test]
fn testFactoryMethodFailsIfDescriptionFactoryIsNull() {
    let error = Uses::create("body", Some(&FqsenResolver::new()), None, None).unwrap_err();
    assert!(is_invalid_argument(&error));
}
