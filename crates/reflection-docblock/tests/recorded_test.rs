//! Generated types and doc comments against PHP's answers
//! (`scripts/record.sh reflection-docblock doc_blocks`).
//!
//! Upstream: none

#![expect(
    clippy::unwrap_used,
    reason = "test helpers may panic, as test functions may"
)]

use std::fs;
use std::path::Path;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_reflection_docblock::DocBlockFactory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::description::Description;
use php2rs_phpdocumentor_reflection_docblock::doc_block::serializer::Serializer;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::InvalidTag;
use php2rs_phpdocumentor_type_resolver::{Context, TypeResolver};
use serde_json::{Value as Json, json};

fn context() -> Context {
    Context::new(
        "My\\Space",
        vec![
            ("Al".to_owned(), "Vendor\\Alias".to_owned()),
            ("m".to_owned(), "\\Mockery".to_owned()),
        ],
    )
}

fn thrown(e: &Thrown) -> Json {
    json!({"throws": e.class, "message": String::from_utf8_lossy(e.message.as_bytes())})
}

/// The name of the type in its `Debug` text.
fn short(debug: &str) -> &str {
    debug
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .next()
        .unwrap_or_default()
}

fn data() -> Json {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/doc_blocks.json");
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

fn compare(cases: &Json, input: &str, answer: impl Fn(&str, &Json) -> Json) {
    let cases = cases.as_array().unwrap();
    let mut failures = Vec::new();
    for case in cases {
        let text = case[input].as_str().unwrap();
        let mut expected = case.clone();
        expected.as_object_mut().unwrap().remove(input);
        // The variants of `Type` have no `_` at the end.
        if let Some(class) = case["class"].as_str() {
            expected["class"] = json!(match class {
                "Self_" => "SelfType",
                _ => class.trim_end_matches('_'),
            });
        }
        let actual = answer(text, case);
        if actual != expected {
            failures.push(format!("{text:?}\n  PHP:  {expected}\n  Rust: {actual}"));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} differ:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}

#[test]
fn types_match_php() {
    let context = context();
    let resolver = TypeResolver::default();
    compare(&data()["types"], "type", |text, _| {
        match resolver.resolve(text, Some(&context)) {
            Ok(ty) => json!({"class": short(&format!("{ty:?}")), "text": ty.to_string()}),
            Err(e) => thrown(&e),
        }
    });
}

fn tag_row(tag: &dyn Tag) -> Json {
    let mut row = vec![
        json!(short(&format!("{tag:?}"))),
        json!(tag.get_name()),
        json!(tag.to_string()),
        json!(
            tag.as_tag_with_type()
                .and_then(|t| t.get_type())
                .map(ToString::to_string)
        ),
        json!(tag.get_description().map(Description::get_body_template)),
    ];
    if let Some(e) = tag
        .downcast_ref::<InvalidTag>()
        .and_then(InvalidTag::get_exception)
    {
        row.push(json!(e.class));
        row.push(json!(String::from_utf8_lossy(e.message.as_bytes())));
    }
    Json::Array(row)
}

#[test]
fn doc_blocks_match_php() {
    let context = context();
    let factory = DocBlockFactory::create_instance(Vec::new()).unwrap();
    compare(&data()["doc_blocks"], "comment", |text, case| {
        let block = match factory.create(text, Some(&context), None) {
            Ok(block) => block,
            Err(e) => return thrown(&e),
        };
        let options = &case["options"];
        let size = |i: usize| options[i].as_u64().map(|n| usize::try_from(n).unwrap());
        let serializer = Serializer::new(
            size(0).unwrap(),
            options[1].as_str().unwrap(),
            options[2].as_bool().unwrap(),
            size(3),
            None,
            options[4].as_str().unwrap(),
        );
        let description = block.get_description();
        json!({
            "summary": block.get_summary(),
            "description": description.get_body_template(),
            "rendered": description.to_string(),
            "inline": description
                .get_tags()
                .iter()
                .map(|t| json!([short(&format!("{t:?}")), t.to_string()]))
                .collect::<Vec<_>>(),
            "template": [block.is_template_start(), block.is_template_end()],
            "tags": block.get_tags().iter().map(|t| tag_row(t.as_ref())).collect::<Vec<_>>(),
            "options": options,
            "serialized": serializer.get_doc_comment(&block),
        })
    });
}
