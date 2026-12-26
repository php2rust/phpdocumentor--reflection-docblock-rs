//! Port of ContextTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/Types/ContextTest.php

use php2rs_phpdocumentor_type_resolver::Context;

fn aliases(entries: &[(&str, &str)]) -> Vec<(String, String)> {
    entries
        .iter()
        .map(|&(alias, fqnn)| (alias.to_owned(), fqnn.to_owned()))
        .collect()
}

#[test]
fn testProvidesANormalizedNamespace() {
    let fixture = Context::new("\\My\\Space", Vec::new());

    assert_eq!(fixture.get_namespace(), "My\\Space");
}

#[test]
fn testInterpretsNamespaceNamedGlobalAsRootNamespace() {
    let fixture = Context::new("global", Vec::new());

    assert_eq!(fixture.get_namespace(), "");
}

#[test]
fn testInterpretsNamespaceNamedDefaultAsRootNamespace() {
    let fixture = Context::new("default", Vec::new());

    assert_eq!(fixture.get_namespace(), "");
}

#[test]
fn testProvidesNormalizedNamespaceAliases() {
    let fixture = Context::new("", aliases(&[("Space", "\\My\\Space")]));
    assert_eq!(
        fixture.get_namespace_aliases(),
        aliases(&[("Space", "My\\Space")])
    );

    let fixture = Context::new("", aliases(&[("Space", "\\My\\Space\\")]));
    assert_eq!(
        fixture.get_namespace_aliases(),
        aliases(&[("Space", "My\\Space")])
    );
}
