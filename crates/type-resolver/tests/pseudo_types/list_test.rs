//! Port of ListTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/ListTest.php

use php2rs_phpdocumentor_type_resolver::Type;
use rstest::rstest;

#[test]
fn testCreateWithoutParams() {
    let ty = Type::list(None);

    assert_eq!(ty.get_original_key_type(), Some(Type::Integer));
    assert_eq!(ty.get_original_value_type(), None);
    assert_eq!(ty.get_key_type(), Some(Type::Integer));
    assert_eq!(ty.get_value_type(), Some(Type::Mixed));
    assert_eq!(ty.underlying_type(), Some(Type::array(None, None)));
}

#[rstest]
#[case::simple_list(Type::list(None), "list")]
#[case::list_of_mixed(Type::list(Some(Type::Mixed)), "list<mixed>")]
#[case::list_of_single_type(Type::list(Some(Type::String)), "list<string>")]
#[case::list_of_compound_type(
    Type::list(Some(Type::compound(vec![Type::Integer, Type::String]))),
    "list<int|string>"
)]
fn testToString(#[case] array: Type, #[case] expected_string: &str) {
    assert_eq!(array.to_string(), expected_string);
}
