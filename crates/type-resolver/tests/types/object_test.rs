//! Port of ObjectTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/Types/ObjectTest.php

use php2rs_phpdocumentor_type_resolver::Type;

use crate::common::fqsen;

#[test]
fn testCreateWithInvalidFqsen() {
    let fqsen = fqsen("\\Foo::BAR");
    let expected = format!(
        "Object types can only refer to a class, interface or trait but a method, function, constant or property was received: {fqsen}"
    );

    let error = Type::object(Some(fqsen)).unwrap_err();

    assert_eq!(error.class, "InvalidArgumentException");
    assert_eq!(error.message.to_string(), expected);
}
