//! Port of IterableTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/Types/IterableTest.php

use php2rs_phpdocumentor_type_resolver::Type;
use rstest::rstest;

#[rstest]
#[case::simple_iterable(Type::iterable(None, None), "iterable")]
#[case::iterable_of_mixed(Type::iterable(Some(Type::Mixed), None), "iterable<mixed>")]
#[case::iterable_of_single_type(Type::iterable(Some(Type::String), None), "iterable<string>")]
#[case::iterable_of_compound_type(
    Type::iterable(Some(Type::compound(vec![Type::Integer, Type::String])), None),
    "iterable<int|string>"
)]
#[case::iterable_with_key_type(
    Type::iterable(Some(Type::String), Some(Type::Integer)),
    "iterable<int, string>"
)]
fn testToString(#[case] iterable: Type, #[case] expected_string: &str) {
    assert_eq!(iterable.to_string(), expected_string);
}
