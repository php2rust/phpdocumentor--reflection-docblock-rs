//! Port of IntegerRangeTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/PseudoTypes/IntegerRangeTest.php

use php2rs_phpdocumentor_type_resolver::Type;
use rstest::rstest;

fn range(min_value: &str, max_value: &str) -> Type {
    Type::IntegerRange {
        min_value: min_value.to_owned(),
        max_value: max_value.to_owned(),
    }
}

#[test]
fn testCreate() {
    let ty = range("-5", "5");

    let Type::IntegerRange {
        min_value,
        max_value,
    } = &ty
    else {
        unreachable!()
    };
    assert_eq!(min_value, "-5");
    assert_eq!(max_value, "5");
    assert_eq!(ty.underlying_type(), Some(Type::Integer));
}

#[rstest]
#[case::simple_int_range(range("-5", "5"), "int<-5, 5>")]
#[case::zero_int_range_v1(range("0", "1"), "int<0, 1>")]
#[case::zero_int_range_v2(range("-5", "0"), "int<-5, 0>")]
#[case::mixed_int_range(range("min", "5"), "int<min, 5>")]
#[case::keyword_int_range(range("min", "max"), "int<min, max>")]
fn testToString(#[case] ty: Type, #[case] expected_string: &str) {
    assert_eq!(ty.to_string(), expected_string);
}
