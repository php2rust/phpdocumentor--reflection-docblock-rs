//! Port of FqsenTest.php.
//!
//! Upstream: phpdocumentor/reflection-common tests/unit/FqsenTest.php

use php2rs_phpdocumentor_reflection_common::Fqsen;
use rstest::rstest;

#[rstest]
#[case::root("\\", "")]
#[case::namespace("\\My\\Space", "Space")]
#[case::function("\\My\\Space\\myFunction()", "myFunction")]
#[case::constant("\\My\\Space\\MY_CONSTANT", "MY_CONSTANT")]
#[case::constant_with_digit("\\My\\Space\\MY_CONSTANT2", "MY_CONSTANT2")]
#[case::class("\\My\\Space\\MyClass", "MyClass")]
#[case::interface("\\My\\Space\\MyInterface", "MyInterface")]
#[case::non_ascii("\\My\\Space\\Option«T»", "Option«T»")]
#[case::trait_("\\My\\Space\\MyTrait", "MyTrait")]
#[case::method("\\My\\Space\\MyClass::myMethod()", "myMethod")]
#[case::property("\\My\\Space\\MyClass::$my_property", "my_property")]
#[case::class_constant("\\My\\Space\\MyClass::MY_CONSTANT", "MY_CONSTANT")]
fn testValidFormats(#[case] fqsen: &str, #[case] name: &str) {
    assert_eq!(Fqsen::new(fqsen).unwrap().get_name(), name);
}

#[rstest]
#[case::wildcard("\\My\\*")]
#[case::dot_function("\\My\\Space\\.()")]
#[case::not_absolute("My\\Space")]
#[case::digit_first("1_function()")]
fn testInValidFormats(#[case] fqsen: &str) {
    let error = Fqsen::new(fqsen).unwrap_err();
    assert_eq!(error.class, "InvalidArgumentException");
}

#[test]
fn testToString() {
    let class_name = Fqsen::new("\\phpDocumentor\\Application").unwrap();
    assert_eq!(class_name.to_string(), "\\phpDocumentor\\Application");
}
