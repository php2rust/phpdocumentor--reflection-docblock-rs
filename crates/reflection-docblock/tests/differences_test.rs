//! The behaviour in `docs/differences.md` that no other test fixes.
//!
//! Upstream: none

#![expect(
    clippy::unwrap_used,
    reason = "test helpers may panic, as test functions may"
)]

use std::fmt::Write as _;

use php2rs_phpdocumentor_reflection_docblock::DocBlockFactory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::description::Description;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Generic;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::formatter::{
    AlignFormatter, Formatter,
};

fn generic(name: &str) -> Box<dyn Tag> {
    Box::new(Generic::new(name, Some(Description::new("text", Vec::new()))).unwrap())
}

/// PHP's `str_repeat()` throws a `ValueError` for the longer name.
#[test]
fn a_tag_longer_than_the_aligned_tags_gets_no_padding() {
    let formatter = AlignFormatter::new(&[generic("a")]);

    assert_eq!("@a text", formatter.format(generic("a").as_ref()));
    assert_eq!("@longertext", formatter.format(generic("longer").as_ref()));
}

/// PHP's `vsprintf()` knows all the conversions.
#[test]
fn a_template_has_only_string_conversions() {
    let description = Description::new("%'*9s", vec![generic("a")]);

    let error = description.render(None).unwrap_err();

    assert_eq!("Unsupported", error.class);
    assert_eq!(
        "vsprintf() format not reproduced by this port: %'*9s",
        error.message.to_string_lossy()
    );
    // `__toString()` throws in PHP for a template that does not render.
    assert!(write!(String::new(), "{description}").is_err());
}

/// The text of the description in `/** Summary. ... */`.
fn description(text: &str) -> String {
    DocBlockFactory::create_instance(Vec::new())
        .unwrap()
        .create(&format!("/** Summary.\n *\n * {text}\n */"), None, None)
        .unwrap()
        .get_description()
        .to_string()
}

/// PHP throws a `PcreException` for both: "Backtrack limit error" and "Jit
/// stacklimit error". With a larger `pcre.backtrack_limit` it gives this
/// text for the first.
#[test]
fn inline_tags_have_no_limit() {
    let expected = format!("{}{}", "{@a } { ".repeat(10), "{@a {} { ".repeat(10));
    assert_eq!(expected.trim_end(), description(&"{@a {} { ".repeat(20)));

    let nested = format!("{}x{}", "{@see A ".repeat(1_500), "}".repeat(1_500));
    assert!(description(&nested).starts_with("{@see \\A {@see \\A "));
}
