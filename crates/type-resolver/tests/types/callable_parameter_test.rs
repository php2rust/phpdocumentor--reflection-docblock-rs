//! Port of CallableParameterTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/Types/CallableParameterTest.php

use php2rs_phpdocumentor_type_resolver::types::{CallableParameter, ParameterFlags};

use crate::common::object;

#[test]
fn testCreate() {
    let ty = object("\\phpDocumentor\\A");
    let name = "param";
    let parameter = CallableParameter::new(
        ty.clone(),
        Some(name),
        ParameterFlags {
            is_reference: true,
            is_variadic: true,
            is_optional: true,
        },
    );

    assert_eq!(parameter.get_type(), &ty);
    assert_eq!(parameter.get_name(), Some(name));
    assert!(parameter.is_optional());
    assert!(parameter.is_reference());
    assert!(parameter.is_variadic());
}
