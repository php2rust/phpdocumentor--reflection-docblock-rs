//! `ContextFactory::createForNamespace()` against the contexts real PHP
//! made for the same sources (`scripts/record.sh type-resolver
//! context_factory`): group uses, keywords as names, `::class`, `->class`,
//! interpolation, several namespaces and inline HTML.
//!
//! Upstream: none

use std::fs;
use std::path::PathBuf;

use php2rs_phpdocumentor_type_resolver::ContextFactory;
use rstest::rstest;
use serde_json::Value;

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("data")
        .join(name)
}

#[expect(
    clippy::unwrap_used,
    reason = "a test helper; it panics as a test does"
)]
fn recorded() -> Vec<Value> {
    serde_json::from_str(&fs::read_to_string(data("context_factory.json")).unwrap()).unwrap()
}

#[expect(
    clippy::unwrap_used,
    reason = "a test helper; it panics as a test does"
)]
fn aliases(case: &Value) -> Vec<(String, String)> {
    case["aliases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|pair| {
            (
                pair[0].as_str().unwrap().to_owned(),
                pair[1].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[rstest]
#[case::group_function_const_and_alias(0)]
#[case::nested_group_and_first_alias_wins(1)]
#[case::keyword_after_object_operator(2)]
#[case::class_constant_skips_to_next_brace(3)]
#[case::relative_name_and_soft_keywords(4)]
#[case::enum_and_interface(5)]
#[case::interpolation_inside_class_and_heredoc(6)]
#[case::braced_namespaces(7)]
#[case::global_namespace(8)]
#[case::inline_html_and_comments(9)]
#[case::closure_use_at_top_level(10)]
#[case::namespace_with_backslashes(11)]
#[case::group_aliases(12)]
#[case::list_and_keywords(13)]
#[case::upstream_test_file(14)]
fn create_for_namespace_matches_php(#[case] index: usize) {
    let recorded = recorded();
    let case = &recorded[index];
    let namespace = case["namespace"].as_str().unwrap();
    let source = case["source"].as_str().map_or_else(
        || fs::read(data("ContextFactoryTest.php")).unwrap(),
        |source| source.as_bytes().to_vec(),
    );

    let context = ContextFactory::new().create_for_namespace(namespace, &source);

    assert_eq!(
        (case["context_namespace"].as_str().unwrap(), aliases(case)),
        (
            context.get_namespace(),
            context.get_namespace_aliases().to_vec()
        )
    );
}

/// `scripts/record.sh type-resolver context_factory_generated`.
#[test]
fn generated_sources_match_php() {
    let path = data("context_factory_generated.json");
    let cases: Vec<Value> = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    let mut failures = Vec::new();
    for case in &cases {
        let source = case["source"].as_str().unwrap();
        let namespace = case["namespace"].as_str().unwrap();
        let context = ContextFactory::new().create_for_namespace(namespace, source.as_bytes());
        if case["context_namespace"].as_str() != Some(context.get_namespace())
            || aliases(case) != context.get_namespace_aliases()
        {
            failures.push(format!("{case}\n  Rust: {context:?}"));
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
