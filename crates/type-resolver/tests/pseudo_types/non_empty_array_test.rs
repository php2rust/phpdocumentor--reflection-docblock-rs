//! Port of NonEmptyArrayTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/NonEmptyArrayTest.php

use php2rs_phpdocumentor_type_resolver::Type;
use rstest::rstest;

#[test]
fn testCreateWithoutParams() {
    let ty = Type::non_empty_array(None, None);

    assert_eq!(ty.get_original_key_type(), None);
    assert_eq!(ty.get_original_value_type(), None);
    assert_eq!(
        ty.get_key_type(),
        Some(Type::compound(vec![Type::String, Type::Integer]))
    );
    assert_eq!(ty.get_value_type(), Some(Type::Mixed));
    assert_eq!(ty.underlying_type(), Some(Type::array(None, None)));
}

#[rstest]
#[case::simple_non_empty_array(Type::non_empty_array(None, None), "non-empty-array")]
#[case::non_empty_array_of_mixed(
    Type::non_empty_array(Some(Type::Mixed), None),
    "non-empty-array<mixed>"
)]
#[case::non_empty_array_of_single_type(
    Type::non_empty_array(Some(Type::String), None),
    "non-empty-array<string>"
)]
#[case::non_empty_array_of_compound_type(
    Type::non_empty_array(Some(Type::compound(vec![Type::Integer, Type::String])), Some(Type::String)),
    "non-empty-array<string, int|string>"
)]
fn testToString(#[case] ty: Type, #[case] expected_string: &str) {
    assert_eq!(ty.to_string(), expected_string);
}
