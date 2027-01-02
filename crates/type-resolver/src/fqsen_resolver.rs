//! Port of `phpDocumentor\Reflection\FqsenResolver`: a class name, as
//! written in a `DocBlock`, made into an FQSEN with the namespace and the
//! `use` aliases of a [`Context`].
//!
//! Upstream: phpdocumentor/type-resolver src/FqsenResolver.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_reflection_common::Fqsen;

use crate::Context;

/// `FqsenResolver`: a class name, as written in a `DocBlock`, made into an
/// FQSEN with the namespace and the `use` aliases of a [`Context`].
#[derive(Debug, Clone, Copy, Default)]
pub struct FqsenResolver;

impl FqsenResolver {
    /// `new FqsenResolver()`.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// `resolve($fqsen, $context)`.
    ///
    /// # Errors
    ///
    /// The `InvalidArgumentException` of `new Fqsen()` for a name that is
    /// not a valid FQSEN.
    #[expect(
        clippy::unused_self,
        reason = "upstream's instance method: `TypeResolver` holds a resolver"
    )]
    pub fn resolve(self, fqsen: &str, context: Option<&Context>) -> Result<Fqsen, Thrown> {
        if fqsen.starts_with('\\') {
            return Fqsen::new(fqsen);
        }
        let root = Context::default();
        Self::resolve_partial_structural_element_name(fqsen, context.unwrap_or(&root))
    }

    fn resolve_partial_structural_element_name(
        ty: &str,
        context: &Context,
    ) -> Result<Fqsen, Thrown> {
        let (first, rest) = match ty.split_once('\\') {
            Some((first, rest)) => (first, Some(rest)),
            None => (ty, None),
        };
        // If the first segment is not an alias, prepend the namespace name.
        let Some(alias) = context.namespace_alias(first) else {
            let namespace = context.get_namespace();
            let separator = if namespace.is_empty() { "" } else { "\\" };
            return Fqsen::new(&format!("\\{namespace}{separator}{ty}"));
        };
        let fqsen = rest.map_or_else(|| format!("\\{alias}"), |rest| format!("\\{alias}\\{rest}"));
        Fqsen::new(&fqsen)
    }
}
