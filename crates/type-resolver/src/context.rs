//! Port of `phpDocumentor\Reflection\Types\Context`: the namespace and
//! the `use` aliases that a type name is resolved against.
//!
//! Upstream: phpdocumentor/type-resolver src/Types/Context.php

/// `Types\Context`: the namespace and the `use` aliases that a type name is
/// resolved against.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Context {
    namespace: String,
    namespace_aliases: Vec<(String, String)>,
}

impl Context {
    /// `new Context($namespace, $namespaceAliases)`: the namespace loses
    /// its outer backslashes (`global` and `default` are the root
    /// namespace); each alias target loses one leading and one trailing
    /// backslash. The aliases are PHP array entries: alias name to
    /// namespace or class name, in order.
    #[must_use]
    pub fn new(namespace: &str, namespace_aliases: Vec<(String, String)>) -> Self {
        let namespace = if namespace == "global" || namespace == "default" {
            String::new()
        } else {
            namespace.trim_matches('\\').to_owned()
        };
        let namespace_aliases = namespace_aliases
            .into_iter()
            .map(|(alias, fqnn)| {
                let fqnn = fqnn.strip_prefix('\\').unwrap_or(&fqnn);
                let fqnn = fqnn.strip_suffix('\\').unwrap_or(fqnn);
                let fqnn = fqnn.to_owned();
                (alias, fqnn)
            })
            .collect();
        Self {
            namespace,
            namespace_aliases,
        }
    }

    /// `getNamespace()`.
    #[must_use]
    pub fn get_namespace(&self) -> &str {
        &self.namespace
    }

    /// `getNamespaceAliases()`.
    #[must_use]
    pub fn get_namespace_aliases(&self) -> &[(String, String)] {
        &self.namespace_aliases
    }

    /// `$namespaceAliases[$alias] ?? null`.
    #[must_use]
    pub fn namespace_alias(&self, alias: &str) -> Option<&str> {
        self.namespace_aliases
            .iter()
            .rev()
            .find(|(name, _)| name == alias)
            .map(|(_, fqnn)| fqnn.as_str())
    }
}
