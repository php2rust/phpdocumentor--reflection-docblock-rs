//! The behaviour in `docs/differences.md` that no other test fixes.
//!
//! Upstream: none

use php2rs_phpdocumentor_type_resolver::ContextFactory;

/// PHP gives `T_BAD_CHARACTER` for the control character and finds `B`.
#[test]
fn the_context_ends_at_a_lexer_error() {
    let context = ContextFactory::new().create_for_namespace("", b"<?php use A; \x01 use B;");

    assert_eq!(
        [("A".to_owned(), "A".to_owned())],
        context.get_namespace_aliases()
    );
}
