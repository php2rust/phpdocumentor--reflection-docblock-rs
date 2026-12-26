//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/InvalidTagTest.php
//!
//! PHP flattens the closures and resources in the backtrace of the error
//! so that the tag can be serialized. A Rust error has no backtrace and
//! holds no closures or resources, so the two tests of that are n/a; the
//! error chain is kept as given.

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::InvalidTag;

#[test]
fn testCreationWithoutError() {
    let tag = InvalidTag::create("Body", "name");
    assert_eq!("name", tag.get_name());
    assert_eq!("@name Body", (&tag as &dyn Tag).render(None));
    assert_eq!(None, tag.get_exception());
}

#[test]
fn testCreationWithError() {
    let exception = Thrown::new("Exception", "", 0);
    let tag = InvalidTag::create("Body", "name").with_error(exception.clone());
    assert_eq!("name", tag.get_name());
    assert_eq!("@name Body", (&tag as &dyn Tag).render(None));
    assert_eq!("Body", tag.to_string());
    assert_eq!(Some(&exception), tag.get_exception());
}

#[test]
fn testCreationWithErrorFromEval() {
    let builder = || Thrown::new("InvalidArgumentException", "", 0);
    let exception = builder();
    let tag = InvalidTag::create("Body", "name").with_error(exception.clone());
    assert_eq!("name", tag.get_name());
    assert_eq!("@name Body", (&tag as &dyn Tag).render(None));
    assert_eq!("Body", tag.to_string());
    assert_eq!(Some(&exception), tag.get_exception());
}
