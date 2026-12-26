//! Upstream: phpdocumentor/reflection-docblock tests/integration/TypedTagsTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::TagWithType;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::{InvalidTag, Method, Param, Var_};
use php2rs_phpdocumentor_type_resolver::Type;
use php2rs_phpdocumentor_type_resolver::types::{
    Callable, CallableParameter, ParameterFlags, ShapeItem,
};
use rstest::rstest;

use crate::common::{doc_block_factory, downcast, fqsen, object};

#[expect(
    clippy::unwrap_used,
    reason = "a test helper; it panics as a test does"
)]
fn type_provider(name: &str) -> Type {
    match name {
        "int" | "integer" => Type::Integer,
        "string" => Type::String,
        "T" => object("\\T"),
        "array" => Type::array(None, None),
        "int[]" => Type::array(Some(Type::Integer), None),
        "int[][]" => Type::array(Some(Type::array(Some(Type::Integer), None)), None),
        "array<int, string>" => Type::array(Some(Type::String), Some(Type::Integer)),
        "array-shape" => Type::ArrayShape(vec![
            ShapeItem::new(Some("foo"), Some(Type::Integer), false),
            ShapeItem::new(Some("bar"), Some(Type::nullable(Type::String)), true),
        ]),
        "Collection<int, string>" => Type::generic(
            Some(fqsen("\\Collection")),
            vec![Type::Integer, Type::String],
        )
        .unwrap(),
        "Collection<TKey, Tvalue>" => Type::generic(
            Some(fqsen("\\Collection")),
            vec![object("\\TKey"), object("\\Tvalue")],
        )
        .unwrap(),
        "Collection<Tvalue>" => {
            Type::generic(Some(fqsen("\\Collection")), vec![object("\\Tvalue")]).unwrap()
        }
        "callable" => Type::Callable(Callable::new(
            "callable",
            vec![
                CallableParameter::new(Type::Integer, Some("foo"), ParameterFlags::default()),
                CallableParameter::new(Type::String, Some("bar"), ParameterFlags::default()),
            ],
            Some(Type::Void),
        )),
        other => panic!("no case {other}"),
    }
}

const ARRAY_SHAPE: &str = "array{
                   foo: int,
                   bar?: ?string
                }";

fn type_text(name: &str) -> &str {
    match name {
        "array-shape" => ARRAY_SHAPE,
        "callable" => "callable(int $foo, string $bar): void",
        other => other,
    }
}

#[rstest]
#[case::int("int")]
#[case::integer("integer")]
#[case::string("string")]
#[case::template("T")]
#[case::array("array")]
#[case::int_list("int[]")]
#[case::int_list_list("int[][]")]
#[case::array_generic("array<int, string>")]
#[case::array_shape("array-shape")]
#[case::collection_int_string("Collection<int, string>")]
#[case::collection_templates("Collection<TKey, Tvalue>")]
#[case::collection_template("Collection<Tvalue>")]
#[case::callable("callable")]
fn testParamFormats(#[case] name: &str) {
    let docblock = format!("/**\n * @param {} $param\n */", type_text(name));
    let phpdoc = doc_block_factory().create(&docblock, None, None).unwrap();
    let tag = downcast::<Param>(phpdoc.get_tags()[0].as_ref());
    assert_eq!(Some(&type_provider(name)), tag.get_type());
}

#[rstest]
#[case::int("int")]
#[case::integer("integer")]
#[case::string("string")]
#[case::template("T")]
#[case::array("array")]
#[case::int_list("int[]")]
#[case::int_list_list("int[][]")]
#[case::array_generic("array<int, string>")]
#[case::array_shape("array-shape")]
#[case::collection_int_string("Collection<int, string>")]
#[case::collection_templates("Collection<TKey, Tvalue>")]
#[case::collection_template("Collection<Tvalue>")]
#[case::callable("callable")]
fn testVarFormats(#[case] name: &str) {
    let docblock = format!("/**\n * @var {} $param\n */", type_text(name));
    let phpdoc = doc_block_factory().create(&docblock, None, None).unwrap();
    let tag = downcast::<Var_>(phpdoc.get_tags()[0].as_ref());
    assert_eq!(Some(&type_provider(name)), tag.get_type());
}

#[rstest]
#[case::int("int")]
#[case::integer("integer")]
#[case::string("string")]
#[case::template("T")]
#[case::array("array")]
#[case::int_list("int[]")]
#[case::int_list_list("int[][]")]
#[case::array_generic("array<int, string>")]
#[case::array_shape("array-shape")]
#[case::collection_int_string("Collection<int, string>")]
#[case::collection_templates("Collection<TKey, Tvalue>")]
#[case::collection_template("Collection<Tvalue>")]
#[case::callable("callable")]
fn testMethodFormats(#[case] name: &str) {
    let ty = type_text(name);
    let docblock = format!("/**\n * @method {ty} setValue({ty} $param)\n */");
    let phpdoc = doc_block_factory().create(&docblock, None, None).unwrap();
    let tag = downcast::<Method>(phpdoc.get_tags()[0].as_ref());
    let expected = type_provider(name);
    assert_eq!(
        (&expected, &expected),
        (tag.get_return_type(), tag.get_parameters()[0].get_type())
    );
}

#[rstest]
#[case::invalid_format_open_lt("array<\\fooo")]
#[case::invalid_format_open_brace("array{\\fooo")]
#[case::invalid_format_open_paren("array(\\fooo")]
#[case::invalid_format_close_gt("array\\fooo>")]
#[case::invalid_format_close_brace("array\\fooo}")]
#[case::invalid_format_close_paren("array\\fooo)")]
fn testInvalidParam(#[case] ty: &str) {
    let docblock = format!("/**\n * @param {ty} $param\n */");
    let phpdoc = doc_block_factory().create(&docblock, None, None).unwrap();
    let tag = downcast::<InvalidTag>(phpdoc.get_tags()[0].as_ref());
    assert_eq!(format!("{ty} $param"), tag.to_string());
}

#[rstest]
#[case::invalid_format_open_lt("array<\\fooo")]
#[case::invalid_format_open_brace("array{\\fooo")]
#[case::invalid_format_open_paren("array(\\fooo")]
#[case::invalid_format_close_gt("array\\fooo>")]
#[case::invalid_format_close_brace("array\\fooo}")]
#[case::invalid_format_close_paren("array\\fooo)")]
fn testInvalidMethod(#[case] ty: &str) {
    let docblock = format!("/**\n * @method {ty} setValue({ty} $param)\n */");
    let phpdoc = doc_block_factory().create(&docblock, None, None).unwrap();
    let tag = downcast::<InvalidTag>(phpdoc.get_tags()[0].as_ref());
    assert_eq!(format!("{ty} setValue({ty} $param)"), tag.to_string());
}
