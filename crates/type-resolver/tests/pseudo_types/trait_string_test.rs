//! Port of TraitStringTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/TraitStringTest.php

use php2rs_phpdocumentor_type_resolver::Type;
use rstest::rstest;

use crate::common::object;

#[test]
fn testCreate() {
    let generic_type = object("\\Foo\\Bar");
    let ty = Type::TraitString(Some(Box::new(generic_type.clone())));

    let Type::TraitString(Some(actual)) = &ty else {
        unreachable!()
    };
    assert_eq!(actual.as_ref(), &generic_type);
    assert_eq!(ty.underlying_type(), Some(Type::String));
}

#[rstest]
#[case::basic(Type::TraitString(None), "trait-string")]
#[case::with_generic(
    Type::TraitString(Some(Box::new(object("\\Foo\\Bar")))),
    "trait-string<\\Foo\\Bar>"
)]
#[case::with_compound_generic(
    Type::TraitString(Some(Box::new(Type::compound(vec![object("\\Foo\\Bar"), object("\\Foo\\Barrr")])))),
    "trait-string<\\Foo\\Bar|\\Foo\\Barrr>"
)]
fn testToString(#[case] ty: Type, #[case] expected_string: &str) {
    assert_eq!(ty.to_string(), expected_string);
}
