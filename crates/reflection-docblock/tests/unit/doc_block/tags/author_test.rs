//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/AuthorTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Author;
use php2rs_phpdocumentor_reflection_docblock::exception::is_invalid_argument;
use rstest::rstest;

use crate::common::RenderedOutput;

#[test]
fn testIfCorrectTagNameIsReturned() {
    let fixture = Author::new("Mike van Riel", "mike@phpdoc.org").unwrap();
    assert_eq!("author", fixture.get_name());
}

#[test]
fn testIfTagCanBeRenderedUsingDefaultFormatter() {
    let fixture = Author::new("Mike van Riel", "mike@phpdoc.org").unwrap();
    assert_eq!(
        "@author Mike van Riel <mike@phpdoc.org>",
        (&fixture as &dyn Tag).render(None)
    );
}

#[test]
fn testIfTagCanBeRenderedUsingSpecificFormatter() {
    let fixture = Author::new("Mike van Riel", "mike@phpdoc.org").unwrap();
    assert_eq!(
        "Rendered output",
        (&fixture as &dyn Tag).render(Some(&RenderedOutput))
    );
}

#[test]
fn testHasTheAuthorName() {
    let expected = "Mike van Riel";
    let fixture = Author::new(expected, "mike@phpdoc.org").unwrap();
    assert_eq!(expected, fixture.get_author_name());
}

#[test]
fn testHasTheAuthorMailAddress() {
    let expected = "mike@phpdoc.org";
    let fixture = Author::new("Mike van Riel", expected).unwrap();
    assert_eq!(expected, fixture.get_email());
}

#[test]
fn testInitializationFailsIfEmailIsNotValid() {
    let error = Author::new("Mike van Riel", "mike").unwrap_err();
    assert!(is_invalid_argument(&error));
}

#[test]
fn testStringRepresentationIsReturned() {
    let fixture = Author::new("Mike van Riel", "mike@phpdoc.org").unwrap();
    assert_eq!("Mike van Riel <mike@phpdoc.org>", fixture.to_string());
    // ---
    let fixture = Author::new("0", "zero@foo.bar").unwrap();
    assert_eq!("0 <zero@foo.bar>", fixture.to_string());
}

#[test]
fn testStringRepresentationIsReturnedWithoutName() {
    let fixture = Author::new("", "mike@phpdoc.org").unwrap();
    assert_eq!("<mike@phpdoc.org>", fixture.to_string());
}

#[test]
fn testStringRepresentationWithEmptyEmail() {
    let fixture = Author::new("Mike van Riel", "").unwrap();
    assert_eq!("Mike van Riel", fixture.to_string());
}

#[rstest]
#[case::name_and_email(
    "Mike van Riel <mike@phpdoc.org>",
    "Mike van Riel <mike@phpdoc.org>",
    "Mike van Riel",
    "mike@phpdoc.org"
)]
#[case::spaces_in_brackets(
    "Mike van Riel < mike@phpdoc.org >",
    "Mike van Riel <mike@phpdoc.org>",
    "Mike van Riel",
    "mike@phpdoc.org"
)]
#[case::name_only("Mike van Riel", "Mike van Riel", "Mike van Riel", "")]
fn testFactoryMethod(
    #[case] input: &str,
    #[case] output: &str,
    #[case] name: &str,
    #[case] email: &str,
) {
    let fixture = Author::create(input).unwrap().unwrap();
    assert_eq!(
        (output.to_owned(), name, email),
        (
            fixture.to_string(),
            fixture.get_author_name(),
            fixture.get_email()
        )
    );
}

#[test]
fn testFactoryMethodReturnsNullIfItCouldNotReadBody() {
    assert_eq!(None, Author::create("dfgr<").unwrap());
}
