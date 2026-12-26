//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/VarTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::{Tag, TagWithType};
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::Var_;
use php2rs_phpdocumentor_type_resolver::Type;

use crate::common::{RenderedOutput, description};

#[test]
fn testIfCorrectTagNameIsReturned() {
    let fixture = Var_::new("myVariable", None, Some(description("Description")));
    assert_eq!("var", fixture.get_name());
}

#[test]
fn testIfVariableNameIsOmittedIfEmpty() {
    let fixture = Var_::new("", None, None);
    assert_eq!("@var", (&fixture as &dyn Tag).render(None));
}

#[test]
fn testIfTagCanBeRenderedUsingDefaultFormatter() {
    let fixture = Var_::new(
        "myVariable",
        Some(Type::String),
        Some(description("Description")),
    );
    assert_eq!(
        "@var string $myVariable Description",
        (&fixture as &dyn Tag).render(None)
    );
    let fixture = Var_::new("myVariable", None, Some(description("Description")));
    assert_eq!(
        "@var $myVariable Description",
        (&fixture as &dyn Tag).render(None)
    );
    let fixture = Var_::new("myVariable", None, None);
    assert_eq!("@var $myVariable", (&fixture as &dyn Tag).render(None));
}

#[test]
fn testIfTagCanBeRenderedUsingSpecificFormatter() {
    let fixture = Var_::new("myVariable", None, None);
    assert_eq!(
        "Rendered output",
        (&fixture as &dyn Tag).render(Some(&RenderedOutput))
    );
}

#[test]
fn testHasVariableName() {
    let expected = "myVariable";
    let fixture = Var_::new(expected, None, None);
    assert_eq!(expected, fixture.get_variable_name());
}

#[test]
fn testHasType() {
    let fixture = Var_::new("myVariable", Some(Type::String), None);
    assert_eq!(Some(&Type::String), fixture.get_type());
}

#[test]
fn testHasDescription() {
    let expected = description("Description");
    let fixture = Var_::new("1.0", None, Some(expected.clone()));
    assert_eq!(Some(&expected), fixture.get_description());
}

#[test]
fn testStringRepresentationIsReturned() {
    let fixture = Var_::new(
        "myVariable",
        Some(Type::String),
        Some(description("Description")),
    );
    assert_eq!("string $myVariable Description", fixture.to_string());
}

#[test]
fn testStringRepresentationIsReturnedWithoutDescription() {
    let fixture = Var_::new("myVariable", None, None);
    assert_eq!("$myVariable", fixture.to_string());
    // ---
    let fixture = Var_::new("myVariable", Some(Type::String), None);
    assert_eq!("string $myVariable", fixture.to_string());
    // ---
    let fixture = Var_::new("myVariable", Some(Type::String), Some(description("")));
    assert_eq!("string $myVariable", fixture.to_string());
}
