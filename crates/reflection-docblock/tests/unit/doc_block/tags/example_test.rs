//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/ExampleTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Example;
use php2rs_phpdocumentor_reflection_docblock::exception::is_invalid_argument;
use rstest::rstest;

#[expect(
    clippy::unwrap_used,
    reason = "a test helper; it panics as a test does"
)]
fn create(body: &str) -> Example {
    Example::create(body).unwrap().unwrap()
}

#[test]
fn testExampleWithoutContent() {
    let tag = create("\"example1.php\"");
    assert_eq!("\"example1.php\"", tag.get_content());
    // `assertEquals('', null)` holds.
    assert_eq!("", tag.get_description().unwrap_or(""));
    assert_eq!("example", tag.get_name());
}

#[test]
fn testWithDescription() {
    let tag = create("\"example1.php\" some text");
    assert_eq!("example1.php", tag.get_file_path());
    assert_eq!(Some("some text"), tag.get_description());
}

#[test]
fn testStartlineIsParsed() {
    let tag = create("\"example1.php\" 10");
    assert_eq!("example1.php", tag.get_file_path());
    assert_eq!(10, tag.get_starting_line());
}

#[test]
fn testAllowOmittingLineCount() {
    let tag = create("\"example1.php\" 10 some text");
    assert_eq!("example1.php", tag.get_file_path());
    assert_eq!(10, tag.get_starting_line());
    assert_eq!(Some("some text"), tag.get_description());
}

#[test]
fn testLengthIsParsed() {
    let tag = create("\"example1.php\" 10 5");
    assert_eq!("example1.php", tag.get_file_path());
    assert_eq!(10, tag.get_starting_line());
    assert_eq!(5, tag.get_line_count());
}

#[test]
fn testStringRepresentationIsReturned() {
    let tag = create("\"example1.php\" 10 5 test text");
    assert_eq!("\"example1.php\" 10 5 test text", tag.to_string());
    // ---
    let tag = create("file://example1.php");
    assert_eq!("file://example1.php", tag.to_string());
    // ---
    let tag = create("0 foo bar");
    assert_eq!("0 foo bar", tag.to_string());
    // ---
    let tag = create("$redisCluster->pttl('key');");
    assert_eq!("$redisCluster->pttl('key');", tag.to_string());
    // ---
    let tag = create(" \"example1.php\" 10 5 test text ");
    assert_eq!("\"example1.php\" 10 5 test text", tag.to_string());
}

#[test]
fn testStringRepresentationIsReturnedWithoutDescription() {
    // `(string) null` is ''.
    let tag = Example::create("").unwrap();
    assert_eq!("", tag.map_or_else(String::new, |tag| tag.to_string()));
}

#[rstest]
#[case::quoted_path(
    "\"example1.php\" 10 5 test text ",
    "example1.php",
    10,
    5,
    Some("test text"),
    "test text"
)]
#[case::path(
    "example1.php 10 5 test text",
    "example1.php",
    10,
    5,
    Some("test text"),
    "test text"
)]
#[case::first_line(
    "example1.php 1 10 test text",
    "example1.php",
    1,
    10,
    Some("test text"),
    "test text"
)]
#[case::path_only("example1.php", "example1.php", 1, 0, None, "example1.php")]
#[case::uri(
    "file://example1.php ",
    "file://example1.php",
    1,
    0,
    Some(""),
    "file://example1.php"
)]
#[case::absolute_path("/example1.php", "/example1.php", 1, 0, None, "/example1.php")]
fn testFactoryMethod(
    #[case] input: &str,
    #[case] file_path: &str,
    #[case] start_line: i64,
    #[case] line_count: i64,
    #[case] description: Option<&str>,
    #[case] content: &str,
) {
    let tag = create(input);
    assert_eq!(
        (
            file_path,
            start_line,
            line_count,
            description,
            content.to_owned()
        ),
        (
            tag.get_file_path(),
            tag.get_starting_line(),
            tag.get_line_count(),
            tag.get_description(),
            tag.get_content()
        )
    );
}

#[rstest]
#[case::invalid_start("/some/path", false, -1, 0, "text")]
#[case::invalid_start_2("/some/path", false, -10, 0, "text")]
#[case::invalid_length("/some/path", false, 1, -1, "text")]
#[case::invalid_length_2("/some/path", false, 1, -10, "text")]
#[case::empty_filepath("", false, 1, 0, "text")]
fn testValidatesArguments(
    #[case] file_path: &str,
    #[case] is_url: bool,
    #[case] start_line: i64,
    #[case] line_count: i64,
    #[case] description: &str,
) {
    let error =
        Example::new(file_path, is_url, start_line, line_count, Some(description)).unwrap_err();
    assert!(is_invalid_argument(&error));
}
