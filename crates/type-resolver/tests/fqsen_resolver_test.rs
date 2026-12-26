//! Port of FqsenResolverTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/FqsenResolverTest.php

use php2rs_phpdocumentor_type_resolver::{Context, FqsenResolver};

fn context(namespace: &str, aliases: &[(&str, &str)]) -> Context {
    Context::new(
        namespace,
        aliases
            .iter()
            .map(|&(alias, fqnn)| (alias.to_owned(), fqnn.to_owned()))
            .collect(),
    )
}

#[test]
fn testResolveFqsen() {
    let fqsen_resolver = FqsenResolver::new();
    let context = context("", &[]);

    let result = fqsen_resolver
        .resolve("\\DocBlock", Some(&context))
        .unwrap();
    assert_eq!(result.to_string(), "\\DocBlock");
}

#[test]
fn testResolveFqsenWithEmoji() {
    let fqsen_resolver = FqsenResolver::new();
    let context = context("", &[]);

    let result = fqsen_resolver
        .resolve("\\My😁DocBlock", Some(&context))
        .unwrap();
    assert_eq!(result.to_string(), "\\My😁DocBlock");
}

#[test]
fn testResolveWithoutContext() {
    let fqsen_resolver = FqsenResolver::new();

    let result = fqsen_resolver.resolve("\\DocBlock", None).unwrap();
    assert_eq!(result.to_string(), "\\DocBlock");
}

#[test]
fn testResolveFromAlias() {
    let fqsen_resolver = FqsenResolver::new();
    let context = context("somens", &[("ns", "some\\other\\ns")]);

    let result = fqsen_resolver.resolve("ns", Some(&context)).unwrap();
    assert_eq!(result.to_string(), "\\some\\other\\ns");
}

#[test]
fn testResolveFromPartialAlias() {
    let fqsen_resolver = FqsenResolver::new();
    let context = context("somens", &[("other", "some\\other")]);

    let result = fqsen_resolver.resolve("other\\ns", Some(&context)).unwrap();
    assert_eq!(result.to_string(), "\\some\\other\\ns");
}

#[test]
fn testResolveThrowsExceptionWhenGarbageInputIsPassed() {
    let fqsen_resolver = FqsenResolver::new();
    let context = context("", &[]);

    let error = fqsen_resolver
        .resolve("this is complete garbage", Some(&context))
        .unwrap_err();
    assert_eq!(error.class, "InvalidArgumentException");
}
