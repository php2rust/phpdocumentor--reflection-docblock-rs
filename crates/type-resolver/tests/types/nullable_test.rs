//! Port of NullableTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/Types/NullableTest.php

use php2rs_phpdocumentor_type_resolver::Type;

#[test]
fn testCreate() {
    let real_type = Type::String;
    let nullable_string = Type::nullable(real_type.clone());

    let Type::Nullable(actual) = &nullable_string else {
        unreachable!()
    };
    assert_eq!(actual.as_ref(), &real_type);
}

#[test]
fn testToString() {
    assert_eq!(Type::nullable(Type::String).to_string(), "?string");
}
