//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/ExampleFinderTest.php

use reflection_docblock::doc_block::example_finder::ExampleFinder;
use reflection_docblock::doc_block::tags::Example;
use rstest::{fixture, rstest};

#[fixture]
fn fixture() -> ExampleFinder {
    ExampleFinder::default()
}

#[rstest]
fn testFileNotFound(fixture: ExampleFinder) {
    let example = Example::new("./example.php", false, 1, 0, Some("Test")).unwrap();
    assert_eq!(
        "** File not found : ./example.php **",
        fixture.find(&example)
    );
}
