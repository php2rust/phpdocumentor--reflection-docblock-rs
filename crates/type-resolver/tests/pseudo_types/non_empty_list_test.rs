//! Port of NonEmptyListTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/NonEmptyListTest.php

use php2rs_phpdocumentor_type_resolver::Type;
use rstest::rstest;

#[test]
fn testCreateWithoutParams() {
    let ty = Type::non_empty_list(None);

    assert_eq!(ty.get_original_key_type(), Some(Type::Integer));
    assert_eq!(ty.get_original_value_type(), None);
    assert_eq!(ty.get_key_type(), Some(Type::Integer));
    assert_eq!(ty.get_value_type(), Some(Type::Mixed));
    assert_eq!(
        ty.underlying_type(),
        Some(Type::array(None, Some(Type::Integer)))
    );
}

#[rstest]
#[case::simple_non_empty_list(Type::non_empty_list(None), "non-empty-list")]
#[case::non_empty_list_of_mixed(Type::non_empty_list(Some(Type::Mixed)), "non-empty-list<mixed>")]
#[case::non_empty_list_of_single_type(
    Type::non_empty_list(Some(Type::String)),
    "non-empty-list<string>"
)]
#[case::non_empty_list_of_compound_type(
    Type::non_empty_list(Some(Type::compound(vec![Type::Integer, Type::String]))),
    "non-empty-list<int|string>"
)]
fn testToString(#[case] array: Type, #[case] expected_string: &str) {
    assert_eq!(array.to_string(), expected_string);
}
