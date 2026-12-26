//! Port of TypeResolverTest.php.
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/TypeResolverTest.php

#![expect(
    clippy::unwrap_used,
    reason = "test helpers may panic, as test functions may"
)]

use php2rs_doctrine_deprecations::VerifyDeprecations;
use php2rs_phpdocumentor_type_resolver::types::{
    Callable, CallableParameter, Conditional, ConditionalForParameter, ParameterFlags, ShapeItem,
    aggregated_get,
};
use php2rs_phpdocumentor_type_resolver::{Context, Type, TypeResolver};
use rstest::rstest;

use crate::common::{fqsen, object};

/// The link of the deprecation of a legacy nullable type.
const LEGACY_NULLABLE: &str = "https://github.com/phpDocumentor/TypeResolver/issues/184";

/// `$fixture->resolve($type, new Context('phpDocumentor'))`, with the checks
/// of the `VerifyDeprecations` trait around it.
fn resolve(ty: &str, expect: fn(&mut VerifyDeprecations, &str)) -> Type {
    let mut verify = VerifyDeprecations::enable_deprecation_tracking();
    expect(&mut verify, LEGACY_NULLABLE);
    let actual = TypeResolver::default()
        .resolve(ty, Some(&context("phpDocumentor")))
        .unwrap();
    verify.verify_deprecations_are_triggered();
    actual
}

fn context(namespace: &str) -> Context {
    Context::new(namespace, Vec::new())
}

/// `$type->get($index)` of a `Compound` or `Intersection`.
fn get(ty: &Type, index: i64) -> Type {
    aggregated_get(&ty.aggregated_types().unwrap(), index)
        .unwrap()
        .clone()
}

/// `new Object_(new Fqsen('\phpDocumentor\...'))`.
fn local(name: &str) -> Type {
    object(&format!("\\phpDocumentor\\{name}"))
}

fn const_expression(owner: Type, expression: &str) -> Type {
    Type::ConstExpression {
        owner: Box::new(owner),
        expression: expression.to_owned(),
    }
}

fn parameter(ty: Type, name: Option<&str>, flags: ParameterFlags) -> CallableParameter {
    CallableParameter::new(ty, name, flags)
}

const ALL: ParameterFlags = ParameterFlags {
    is_reference: true,
    is_variadic: true,
    is_optional: true,
};

#[rstest]
#[case::string("string", "String_")]
#[case::class_string("class-string", "ClassString")]
#[case::html_escaped_string("html-escaped-string", "HtmlEscapedString")]
#[case::lowercase_string("lowercase-string", "LowercaseString")]
#[case::non_empty_lowercase_string("non-empty-lowercase-string", "NonEmptyLowercaseString")]
#[case::non_empty_string("non-empty-string", "NonEmptyString")]
#[case::numeric_string("numeric-string", "NumericString")]
#[case::numeric("numeric", "Numeric_")]
#[case::trait_string("trait-string", "TraitString")]
#[case::int("int", "Integer")]
#[case::integer("integer", "Integer")]
#[case::positive_int("positive-int", "PositiveInteger")]
#[case::negative_int("negative-int", "NegativeInteger")]
#[case::float("float", "Float_")]
#[case::double("double", "Float_")]
#[case::bool("bool", "Boolean")]
#[case::boolean("boolean", "Boolean")]
#[case::true_is_boolean("true", "Boolean")]
#[case::true_("true", "True_")]
#[case::false_is_boolean("false", "Boolean")]
#[case::false_("false", "False_")]
#[case::resource("resource", "Resource_")]
#[case::open_resource("open-resource", "OpenResource")]
#[case::closed_resource("closed-resource", "ClosedResource")]
#[case::null("null", "Null_")]
#[case::callable("callable", "Callable_")]
#[case::callable_string("callable-string", "CallableString")]
#[case::callback("callback", "Callable_")]
#[case::array("array", "Array_")]
#[case::callable_array("callable-array", "CallableArray")]
#[case::array_key("array-key", "ArrayKey")]
#[case::scalar("scalar", "Scalar")]
#[case::object("object", "Object_")]
#[case::mixed("mixed", "Mixed_")]
#[case::void("void", "Void_")]
#[case::this("$this", "This")]
#[case::static_("static", "Static_")]
#[case::self_("self", "Self_")]
#[case::parent("parent", "Parent_")]
#[case::iterable("iterable", "Iterable_")]
#[case::never("never", "Never_")]
#[case::never_return("never-return", "NeverReturn")]
#[case::never_returns("never-returns", "NeverReturns")]
#[case::no_return("no-return", "NoReturn")]
#[case::literal_string("literal-string", "LiteralString")]
#[case::list("list", "List_")]
#[case::non_empty_list("non-empty-list", "NonEmptyList")]
#[case::non_empty_array("non-empty-array", "NonEmptyArray")]
#[case::non_falsy_string("non-falsy-string", "NonFalsyString")]
#[case::truthy_string("truthy-string", "TruthyString")]
#[case::non_positive_int("non-positive-int", "NonPositiveInteger")]
#[case::non_negative_int("non-negative-int", "NonNegativeInteger")]
#[case::non_zero_int("non-zero-int", "NonZeroInteger")]
fn testResolvingKeywords(#[case] keyword: &str, #[case] expected_class: &str) {
    let fixture = TypeResolver::default();

    let resolved_type = fixture.resolve(keyword, Some(&context(""))).unwrap();
    assert!(resolved_type.instance_of(expected_class));

    let resolved_type = fixture.resolve(keyword, None).unwrap();
    assert!(resolved_type.instance_of(expected_class));
}

#[rstest]
#[case::namespace("\\phpDocumentor\\Reflection")]
#[case::class("\\phpDocumentor\\Reflection\\DocBlock")]
#[case::class_with_emoji("\\My😁Class")]
fn testResolvingFQSENs(#[case] fqsen: &str) {
    let fixture = TypeResolver::default();

    let resolved_type = fixture.resolve(fqsen, Some(&context(""))).unwrap();

    assert!(resolved_type.instance_of("Object_"));
    assert!(resolved_type.get_fqsen().is_some());
    assert_eq!(resolved_type.to_string(), fqsen);
}

#[test]
fn testResolvingRelativeQSENsBasedOnNamespace() {
    let fixture = TypeResolver::default();

    let resolved_type = fixture
        .resolve("DocBlock", Some(&context("phpDocumentor\\Reflection")))
        .unwrap();

    assert!(resolved_type.instance_of("Object_"));
    assert!(resolved_type.get_fqsen().is_some());
    assert_eq!(
        resolved_type.to_string(),
        "\\phpDocumentor\\Reflection\\DocBlock"
    );
}

#[test]
fn testResolvingRelativeQSENsBasedOnNamespaceAlias() {
    let fixture = TypeResolver::default();

    let resolved_type = fixture
        .resolve(
            "m\\Array_",
            Some(&Context::new(
                "phpDocumentor\\Reflection",
                vec![(
                    "m".to_owned(),
                    "\\phpDocumentor\\Reflection\\Types".to_owned(),
                )],
            )),
        )
        .unwrap();

    assert!(resolved_type.instance_of("Object_"));
    assert!(resolved_type.get_fqsen().is_some());
    assert_eq!(
        resolved_type.to_string(),
        "\\phpDocumentor\\Reflection\\Types\\Array_"
    );
}

#[test]
fn testResolvingTypedArrays() {
    let fixture = TypeResolver::default();

    let resolved_type = fixture.resolve("string[]", Some(&context(""))).unwrap();

    assert!(resolved_type.instance_of("Array_"));
    assert_eq!(resolved_type.to_string(), "string[]");
    assert!(
        resolved_type
            .get_key_type()
            .unwrap()
            .instance_of("Compound")
    );
    assert!(
        resolved_type
            .get_value_type()
            .unwrap()
            .instance_of("String_")
    );
}

#[test]
fn testResolvingNullableTypes() {
    let fixture = TypeResolver::default();

    let resolved_type = fixture.resolve("?string", Some(&context(""))).unwrap();

    assert!(resolved_type.instance_of("Nullable"));
    let Type::Nullable(actual_type) = &resolved_type else {
        unreachable!()
    };
    assert!(actual_type.instance_of("String_"));
    assert_eq!(resolved_type.to_string(), "?string");
}

#[test]
fn testResolvingNestedTypedArrays() {
    let fixture = TypeResolver::default();

    let resolved_type = fixture.resolve("string[][]", Some(&context(""))).unwrap();

    assert!(resolved_type.instance_of("Array_"));
    let child_value_type = resolved_type.get_value_type().unwrap();
    assert_eq!(resolved_type.to_string(), "string[][]");
    assert!(
        resolved_type
            .get_key_type()
            .unwrap()
            .instance_of("Compound")
    );
    assert!(child_value_type.instance_of("Array_"));
    assert_eq!(child_value_type.to_string(), "string[]");
    assert!(
        child_value_type
            .get_key_type()
            .unwrap()
            .instance_of("Compound")
    );
    assert!(
        child_value_type
            .get_value_type()
            .unwrap()
            .instance_of("String_")
    );
}

#[test]
fn testResolvingCompoundTypes() {
    let fixture = TypeResolver::default();

    let resolved_type = fixture
        .resolve(
            "string|Reflection\\DocBlock",
            Some(&context("phpDocumentor")),
        )
        .unwrap();

    assert!(resolved_type.instance_of("Compound"));
    assert_eq!(
        resolved_type.to_string(),
        "string|\\phpDocumentor\\Reflection\\DocBlock"
    );
    let first_type = get(&resolved_type, 0);
    let second_type = get(&resolved_type, 1);
    assert!(first_type.instance_of("String_"));
    assert!(second_type.instance_of("Object_"));
    assert!(second_type.get_fqsen().is_some());
}

#[test]
fn testResolvingAmpersandCompoundTypes() {
    let fixture = TypeResolver::default();

    let resolved_type = fixture
        .resolve(
            "Reflection\\DocBlock&\\PHPUnit\\Framework\\MockObject\\MockObject ",
            Some(&context("phpDocumentor")),
        )
        .unwrap();

    assert!(resolved_type.instance_of("Intersection"));
    assert_eq!(
        resolved_type.to_string(),
        "\\phpDocumentor\\Reflection\\DocBlock&\\PHPUnit\\Framework\\MockObject\\MockObject"
    );
    let first_type = get(&resolved_type, 0);
    let second_type = get(&resolved_type, 1);
    assert!(first_type.instance_of("Object_"));
    assert!(first_type.get_fqsen().is_some());
    assert!(second_type.instance_of("Object_"));
    assert!(second_type.get_fqsen().is_some());
}

#[test]
fn testResolvingMixedCompoundTypes() {
    let fixture = TypeResolver::default();

    let resolved_type = fixture
        .resolve(
            "(Reflection\\DocBlock&\\PHPUnit\\Framework\\MockObject\\MockObject)|null",
            Some(&context("phpDocumentor")),
        )
        .unwrap();

    assert!(resolved_type.instance_of("Compound"));
    assert_eq!(
        resolved_type.to_string(),
        "(\\phpDocumentor\\Reflection\\DocBlock&\\PHPUnit\\Framework\\MockObject\\MockObject)|null"
    );
    let first_type = get(&resolved_type, 0);
    let second_type = get(&resolved_type, 1);
    assert!(first_type.instance_of("Expression"));
    assert_eq!(
        first_type.to_string(),
        "(\\phpDocumentor\\Reflection\\DocBlock&\\PHPUnit\\Framework\\MockObject\\MockObject)"
    );
    assert!(second_type.instance_of("Null_"));

    let Type::Expression(resolved_type) = &first_type else {
        unreachable!()
    };
    assert!(resolved_type.instance_of("Intersection"));
    let first_sub_type = get(resolved_type, 0);
    let second_sub_type = get(resolved_type, 1);
    assert!(first_sub_type.instance_of("Object_"));
    assert!(first_sub_type.get_fqsen().is_some());
    assert!(second_sub_type.instance_of("Object_"));
    assert!(second_sub_type.get_fqsen().is_some());
}

#[test]
fn testResolvingCompoundTypedArrayTypes() {
    let fixture = TypeResolver::default();

    let resolved_type = fixture
        .resolve(
            "\\stdClass[]|Reflection\\DocBlock[]",
            Some(&context("phpDocumentor")),
        )
        .unwrap();

    assert!(resolved_type.instance_of("Compound"));
    assert_eq!(
        resolved_type.to_string(),
        "\\stdClass[]|\\phpDocumentor\\Reflection\\DocBlock[]"
    );
    let first_type = get(&resolved_type, 0);
    let second_type = get(&resolved_type, 1);
    assert!(first_type.instance_of("Array_"));
    assert!(second_type.instance_of("Array_"));
    assert!(first_type.get_value_type().unwrap().instance_of("Object_"));
    assert!(second_type.get_value_type().unwrap().instance_of("Object_"));
}

#[test]
fn testResolvingArrayExpressionObjectsTypes() {
    let fixture = TypeResolver::default();

    let resolved_type = fixture
        .resolve(
            "(\\stdClass|Reflection\\DocBlock)[]",
            Some(&context("phpDocumentor")),
        )
        .unwrap();

    assert!(resolved_type.instance_of("Array_"));
    assert_eq!(
        resolved_type.to_string(),
        "array<\\stdClass|\\phpDocumentor\\Reflection\\DocBlock>"
    );
    let value_type = resolved_type.get_value_type().unwrap();
    assert!(value_type.instance_of("Compound"));
    assert!(get(&value_type, 0).instance_of("Object_"));
    assert!(get(&value_type, 1).instance_of("Object_"));
}

#[test]
fn testResolvingArrayExpressionSimpleTypes() {
    let fixture = TypeResolver::default();

    let resolved_type = fixture
        .resolve("(string|\\stdClass|boolean)[]", Some(&context("")))
        .unwrap();

    assert!(resolved_type.instance_of("Array_"));
    assert_eq!(resolved_type.to_string(), "array<string|\\stdClass|bool>");
    let value_type = resolved_type.get_value_type().unwrap();
    assert!(value_type.instance_of("Compound"));
    assert!(get(&value_type, 0).instance_of("String_"));
    assert!(get(&value_type, 1).instance_of("Object_"));
    assert!(get(&value_type, 2).instance_of("Boolean"));
}

#[test]
fn testResolvingArrayOfArrayExpressionTypes() {
    let fixture = TypeResolver::default();

    let resolved_type = fixture
        .resolve("(string|\\stdClass)[][]", Some(&context("")))
        .unwrap();

    assert!(resolved_type.instance_of("Array_"));
    assert_eq!(resolved_type.to_string(), "array<array<string|\\stdClass>>");
    let parent_array_type = resolved_type.get_value_type().unwrap();
    assert!(parent_array_type.instance_of("Array_"));
    let value_type = parent_array_type.get_value_type().unwrap();
    assert!(value_type.instance_of("Compound"));
    assert!(get(&value_type, 0).instance_of("String_"));
    assert!(get(&value_type, 1).instance_of("Object_"));
}

#[test]
fn testReturnEmptyCompoundOnAnUnclosedArrayExpressionType() {
    let fixture = TypeResolver::default();

    let error = fixture
        .resolve("(string|\\stdClass", Some(&context("")))
        .unwrap_err();

    assert_eq!(error.class, "RuntimeException");
}

#[test]
fn testResolvingArrayExpressionOrCompoundTypes() {
    let fixture = TypeResolver::default();

    let resolved_type = fixture
        .resolve("\\stdClass|(string|\\stdClass)[]|bool", Some(&context("")))
        .unwrap();

    assert!(resolved_type.instance_of("Compound"));
    assert_eq!(
        resolved_type.to_string(),
        "\\stdClass|array<string|\\stdClass>|bool"
    );
    let first_type = get(&resolved_type, 0);
    assert!(first_type.instance_of("Object_"));
    let second_type = get(&resolved_type, 1);
    assert!(second_type.instance_of("Array_"));
    let third_type = get(&resolved_type, 2);
    assert!(third_type.instance_of("Boolean"));

    let value_type = second_type.get_value_type().unwrap();
    assert!(value_type.instance_of("Compound"));
    assert!(get(&value_type, 0).instance_of("String_"));
    assert!(get(&value_type, 1).instance_of("Object_"));
}

#[test]
fn testResolvingIterableExpressionSimpleTypes() {
    let fixture = TypeResolver::default();

    let resolved_type = fixture
        .resolve("iterable<string|\\stdClass|boolean>", Some(&context("")))
        .unwrap();

    assert!(resolved_type.instance_of("Iterable_"));
    assert_eq!(
        resolved_type.to_string(),
        "iterable<string|\\stdClass|bool>"
    );
    let value_type = resolved_type.get_value_type().unwrap();
    assert!(value_type.instance_of("Compound"));
    assert!(get(&value_type, 0).instance_of("String_"));
    assert!(get(&value_type, 1).instance_of("Object_"));
    assert!(get(&value_type, 2).instance_of("Boolean"));
}

/// The parameter order: `integer[]|string[]` is a union of two arrays,
/// not an array of `integer[]|string`.
#[test]
fn testResolvingCompoundTypesWithTwoArrays() {
    let fixture = TypeResolver::default();

    let resolved_type = fixture
        .resolve("integer[]|string[]", Some(&context("")))
        .unwrap();

    assert!(resolved_type.instance_of("Compound"));
    assert_eq!(resolved_type.to_string(), "int[]|string[]");
    let first_type = get(&resolved_type, 0);
    let second_type = get(&resolved_type, 1);
    assert!(first_type.instance_of("Array_"));
    assert!(first_type.get_value_type().unwrap().instance_of("Integer"));
    assert!(second_type.instance_of("Array_"));
    assert!(second_type.get_value_type().unwrap().instance_of("String_"));
}

/// PHP adds a mock class of `Type`; here the keyword gets a function
/// that makes a new value each time.
#[test]
fn testAddingAKeyword() {
    let mut fixture = TypeResolver::default();
    fixture.add_keyword("mock", || Type::StringValue("mock".to_owned()));

    let result = fixture.resolve("mock", Some(&context(""))).unwrap();
    assert_eq!(result, Type::StringValue("mock".to_owned()));
}

#[test]
fn testExceptionIsThrownIfTypeIsEmpty() {
    let fixture = TypeResolver::default();

    let error = fixture.resolve(" ", Some(&context(""))).unwrap_err();

    assert_eq!(error.class, "InvalidArgumentException");
}

#[test]
fn testInvalidArrayOperator() {
    let fixture = TypeResolver::default();

    let error = fixture.resolve("[]", Some(&context(""))).unwrap_err();

    assert_eq!(error.class, "RuntimeException");
}

#[test]
fn testArrayKeyValueSpecification() {
    let fixture = TypeResolver::default();

    let ty = fixture
        .resolve("array<string,array<int,string>>", Some(&context("")))
        .unwrap();

    assert_eq!(
        ty,
        Type::array(
            Some(Type::array(Some(Type::String), Some(Type::Integer))),
            Some(Type::String)
        )
    );
}

#[rstest]
// typeProvider
#[case::string("string", Type::String)]
#[case::parenthesized("( string )", Type::String)]
#[case::fqsen("\\Foo\\Bar\\Baz", object("\\Foo\\Bar\\Baz"))]
#[case::union("string|int", Type::compound(vec![Type::String, Type::Integer]))]
#[case::intersection("string&int", Type::intersection(vec![Type::String, Type::Integer]))]
#[case::intersection_with_union(
    "string & (int | float)",
    Type::intersection(vec![
        Type::String,
        Type::expression(Type::compound(vec![Type::Integer, Type::Float])),
    ])
)]
#[case::dnf(
    "(A&B)|C|(D&E)",
    Type::compound(vec![
        Type::expression(Type::intersection(vec![local("A"), local("B")])),
        local("C"),
        Type::expression(Type::intersection(vec![local("D"), local("E")])),
    ])
)]
#[case::array("array", Type::array(None, None))]
#[case::string_array("string[]", Type::array(Some(Type::String), None))]
#[case::mixed_array("mixed[]", Type::array(Some(Type::Mixed), None))]
#[case::this("$this", Type::This)]
#[case::nullable("?int", Type::nullable(Type::Integer))]
#[case::static_("static", Type::Static(Vec::new()))]
#[case::self_("self", Type::SelfType(Vec::new()))]
#[case::conditional_for_parameter(
    "($size is positive-int ? non-empty-array : array)",
    Type::ConditionalForParameter(ConditionalForParameter {
        negated: false,
        parameter_name: "size".to_owned(),
        target_type: Box::new(Type::PositiveInteger),
        if_type: Box::new(Type::non_empty_array(None, None)),
        else_type: Box::new(Type::array(None, None)),
    })
)]
#[case::negated_conditional_for_parameter(
    "($size is not positive-int ? non-empty-array : int)",
    Type::ConditionalForParameter(ConditionalForParameter {
        negated: true,
        parameter_name: "size".to_owned(),
        target_type: Box::new(Type::PositiveInteger),
        if_type: Box::new(Type::non_empty_array(None, None)),
        else_type: Box::new(Type::Integer),
    })
)]
#[case::conditional(
    "(T is int ? static : array<static>)",
    Type::Conditional(Conditional {
        negated: false,
        subject_type: Box::new(local("T")),
        target_type: Box::new(Type::Integer),
        if_type: Box::new(Type::Static(Vec::new())),
        else_type: Box::new(Type::array(Some(Type::Static(Vec::new())), None)),
    })
)]
#[case::negated_conditional(
    "(T is not int ? self : array<static>)",
    Type::Conditional(Conditional {
        negated: true,
        subject_type: Box::new(local("T")),
        target_type: Box::new(Type::Integer),
        if_type: Box::new(Type::SelfType(Vec::new())),
        else_type: Box::new(Type::array(Some(Type::Static(Vec::new())), None)),
    })
)]
#[case::offset_access(
    "MyArray['bar']",
    Type::OffsetAccess {
        ty: Box::new(local("MyArray")),
        offset: Box::new(Type::StringValue("bar".to_owned())),
    }
)]
#[case::float_value("100.5", Type::FloatValue(100.5))]
// genericsProvider
#[case::array_with_key(
    "array<int, Foo\\Bar>",
    Type::array(Some(local("Foo\\Bar")), Some(Type::Integer))
)]
#[case::array_key_of(
    "array<key-of<Foo\\Bar::SOME_CONSTANT>, string>",
    Type::array(
        Some(Type::String),
        Some(Type::KeyOf(Box::new(const_expression(local("Foo\\Bar"), "SOME_CONSTANT")))),
    )
)]
#[case::array_value_of(
    "array<value-of<Foo\\Bar::SOME_CONSTANT>, string>",
    Type::array(
        Some(Type::String),
        Some(Type::ValueOf(Box::new(const_expression(local("Foo\\Bar"), "SOME_CONSTANT")))),
    )
)]
#[case::array_const_wildcard(
    "array<Foo\\Bar::*, string>",
    Type::array(Some(Type::String), Some(const_expression(local("Foo\\Bar"), "*")))
)]
#[case::array_self_constants(
    "array<self::SOME_CONSTANT_FIRST|self::SOME_CONSTANT_SECOND, string>",
    Type::array(
        Some(Type::String),
        Some(Type::compound(vec![
            const_expression(Type::SelfType(Vec::new()), "SOME_CONSTANT_FIRST"),
            const_expression(Type::SelfType(Vec::new()), "SOME_CONSTANT_SECOND"),
        ])),
    )
)]
#[case::array_union_key(
    "array<string|int, Foo\\Bar>",
    Type::array(Some(local("Foo\\Bar")), Some(Type::compound(vec![Type::String, Type::Integer])))
)]
#[case::non_empty_array_of_union(
    "non-empty-array<string|int>",
    Type::non_empty_array(Some(Type::compound(vec![Type::String, Type::Integer])), None)
)]
#[case::non_empty_array_with_key(
    "non-empty-array<string|int, Foo\\Bar>",
    Type::non_empty_array(Some(local("Foo\\Bar")), Some(Type::compound(vec![Type::String, Type::Integer])))
)]
#[case::array_of_generic(
    "Collection<array-key, int>[]",
    Type::array(
        Some(Type::generic(Some(fqsen("\\phpDocumentor\\Collection")), vec![Type::ArrayKey, Type::Integer]).unwrap()),
        None,
    )
)]
#[case::class_string("class-string", Type::ClassString(None))]
#[case::class_string_of("class-string<Foo>", Type::ClassString(Some(Box::new(local("Foo")))))]
#[case::class_string_of_union(
    "class-string<Foo|Bar>",
    Type::ClassString(Some(Box::new(Type::compound(vec![local("Foo"), local("Bar")]))))
)]
#[case::interface_string("interface-string", Type::InterfaceString(None))]
#[case::interface_string_of(
    "interface-string<Foo>",
    Type::InterfaceString(Some(Box::new(local("Foo"))))
)]
#[case::interface_string_of_union(
    "interface-string<Foo|Bar>",
    Type::InterfaceString(Some(Box::new(Type::compound(vec![local("Foo"), local("Bar")]))))
)]
#[case::trait_string("trait-string", Type::TraitString(None))]
#[case::trait_string_of("trait-string<Foo>", Type::TraitString(Some(Box::new(local("Foo")))))]
#[case::trait_string_of_union(
    "trait-string<Foo|Bar>",
    Type::TraitString(Some(Box::new(Type::compound(vec![local("Foo"), local("Bar")]))))
)]
#[case::enum_string("enum-string", Type::EnumString(None))]
#[case::enum_string_of(
    "enum-string<MyEnum>",
    Type::EnumString(Some(Box::new(local("MyEnum"))))
)]
#[case::enum_string_of_union(
    "enum-string<MyEnumFirst|MyEnumSecond>",
    Type::EnumString(Some(Box::new(Type::compound(vec![local("MyEnumFirst"), local("MyEnumSecond")]))))
)]
#[case::list_of("List<Foo>", Type::list(Some(local("Foo"))))]
#[case::non_empty_list_of("non-empty-list<Foo>", Type::non_empty_list(Some(local("Foo"))))]
#[case::int_range(
    "int<1, 100>",
    Type::IntegerRange {
        min_value: "1".to_owned(),
        max_value: "100".to_owned(),
    }
)]
#[case::key_of(
    "key-of<Type::ARRAY_CONST>",
    Type::KeyOf(Box::new(const_expression(local("Type"), "ARRAY_CONST")))
)]
#[case::value_of(
    "value-of<Type::ARRAY_CONST>",
    Type::ValueOf(Box::new(const_expression(local("Type"), "ARRAY_CONST")))
)]
#[case::int_mask(
    "int-mask<1, 2, 4>",
    Type::IntMask(vec![Type::IntegerValue(1), Type::IntegerValue(2), Type::IntegerValue(4)])
)]
#[case::int_mask_of(
    "int-mask-of<1|2|4>",
    Type::IntMaskOf(Box::new(Type::compound(vec![
        Type::IntegerValue(1),
        Type::IntegerValue(2),
        Type::IntegerValue(4),
    ])))
)]
#[case::int_mask_of_constants(
    "int-mask-of<Foo::INT_*>",
    Type::IntMaskOf(Box::new(const_expression(local("Foo"), "INT_*")))
)]
#[case::iterable_with_key(
    "iterable<int, string>",
    Type::iterable(Some(Type::String), Some(Type::Integer))
)]
#[case::static_of(
    "static<FirstClass, SecondClass, ThirdClass>",
    Type::Static(vec![local("FirstClass"), local("SecondClass"), local("ThirdClass")])
)]
#[case::self_of(
    "self<FirstClass, SecondClass, ThirdClass>",
    Type::SelfType(vec![local("FirstClass"), local("SecondClass"), local("ThirdClass")])
)]
#[case::array_of_mixed("array<mixed>", Type::array(Some(Type::Mixed), None))]
#[case::iterable_of_mixed("iterable<mixed>", Type::iterable(Some(Type::Mixed), None))]
#[case::non_empty_array_of_mixed(
    "non-empty-array<mixed>",
    Type::non_empty_array(Some(Type::Mixed), None)
)]
#[case::non_empty_list_of_mixed("non-empty-list<mixed>", Type::non_empty_list(Some(Type::Mixed)))]
#[case::properties_of(
    "properties-of<self>",
    Type::PropertiesOf(Box::new(Type::SelfType(Vec::new())))
)]
#[case::public_properties_of(
    "public-properties-of<self>",
    Type::PublicPropertiesOf(Box::new(Type::SelfType(Vec::new())))
)]
#[case::protected_properties_of(
    "protected-properties-of<self>",
    Type::ProtectedPropertiesOf(Box::new(Type::SelfType(Vec::new())))
)]
#[case::private_properties_of(
    "private-properties-of<self>",
    Type::PrivatePropertiesOf(Box::new(Type::SelfType(Vec::new())))
)]
// callableProvider
#[case::callable("callable", Type::Callable(Callable::default()))]
#[case::pure_callable(
    "pure-callable(int): int",
    Type::Callable(Callable::new(
        "pure-callable",
        vec![parameter(Type::Integer, None, ParameterFlags::default())],
        Some(Type::Integer),
    ))
)]
#[case::callable_without_return_type("callable()", Type::Callable(Callable::default()))]
#[case::callable_with_return_type(
    "callable(): Foo",
    Type::Callable(Callable::new("callable", Vec::new(), Some(local("Foo"))))
)]
#[case::closure(
    "Closure(): Foo",
    Type::Callable(Callable::new("Closure", Vec::new(), Some(local("Foo"))))
)]
#[case::fully_qualified_closure(
    "\\Closure(): Foo",
    Type::Callable(Callable::new("\\Closure", Vec::new(), Some(local("Foo"))))
)]
#[case::callable_returning_intersection(
    "callable(): (Foo&Bar)",
    Type::Callable(Callable::new(
        "callable",
        Vec::new(),
        Some(Type::intersection(vec![local("Foo"), local("Bar")])),
    ))
)]
#[case::callable_with_parameters(
    "callable(A&...$a=, B&...=, C): Foo",
    Type::Callable(Callable::new(
        "callable",
        vec![
            parameter(local("A"), Some("a"), ALL),
            parameter(local("B"), None, ALL),
            parameter(local("C"), None, ParameterFlags::default()),
        ],
        Some(local("Foo")),
    ))
)]
#[case::closure_returning_callable(
    "Closure(mixed): (callable(mixed): mixed)",
    Type::Callable(Callable::new(
        "Closure",
        vec![parameter(Type::Mixed, None, ParameterFlags::default())],
        Some(Type::Callable(Callable::new(
            "callable",
            vec![parameter(Type::Mixed, None, ParameterFlags::default())],
            Some(Type::Mixed),
        ))),
    ))
)]
// constExpressions
#[case::integer_value("123", Type::IntegerValue(123))]
#[case::true_("true", Type::True)]
#[case::float_value_2("123.2", Type::FloatValue(123.2))]
#[case::string_value("\"bar\"", Type::StringValue("bar".to_owned()))]
#[case::class_constant("Foo::FOO_CONSTANT", const_expression(local("Foo"), "FOO_CONSTANT"))]
#[case::class_constant_wildcard("Foo::FOO_*", const_expression(local("Foo"), "FOO_*"))]
#[case::self_constants_or_null(
    "self::*|null",
    Type::compound(vec![const_expression(Type::SelfType(Vec::new()), "*"), Type::Null])
)]
// shapeStructures
#[case::array_shape(
    "array{foo: string, bar: int}",
    Type::ArrayShape(vec![
        ShapeItem::new(Some("foo"), Some(Type::String), false),
        ShapeItem::new(Some("bar"), Some(Type::Integer), false),
    ])
)]
#[case::array_shape_without_keys(
    "array{string, int}",
    Type::ArrayShape(vec![
        ShapeItem::new(None, Some(Type::String), false),
        ShapeItem::new(None, Some(Type::Integer), false),
    ])
)]
#[case::array_shape_with_optional_key(
    "array{foo?: string, bar: int}",
    Type::ArrayShape(vec![
        ShapeItem::new(Some("foo"), Some(Type::String), true),
        ShapeItem::new(Some("bar"), Some(Type::Integer), false),
    ])
)]
#[case::object_shape(
    "object{foo: string, bar: int}",
    Type::ObjectShape(vec![
        ShapeItem::new(Some("foo"), Some(Type::String), false),
        ShapeItem::new(Some("bar"), Some(Type::Integer), false),
    ])
)]
#[case::list_shape(
    "list{1}",
    Type::ListShape(vec![ShapeItem::new(None, Some(Type::IntegerValue(1)), false)])
)]
fn testTypeBuilding(#[case] ty: &str, #[case] expected: Type) {
    let actual = resolve(
        ty,
        VerifyDeprecations::expect_no_deprecation_with_identifier,
    );

    assert_eq!(actual, expected);
}

#[rstest]
#[case::nullable_or_bool("?string |bool")]
#[case::nullable_or_nullable("?string|?bool")]
#[case::nullable_or_nullable_or_null("?string|?bool|null")]
#[case::nullable_or_two_types("?string|bool|Foo")]
#[case::nullable_and_bool("?string&bool")]
#[case::nullable_and_bool_or_class("?string&bool|Foo")]
#[case::nullable_and_nullable_or_null("?string&?bool|null")]
fn testTypeBuildingThrowsError(#[case] ty: &str) {
    let actual = resolve(ty, VerifyDeprecations::expect_deprecation_with_identifier);

    assert_eq!(actual, Type::nullable(Type::String));
}

#[test]
fn testCreateTypeFromNull() {
    let fixture = TypeResolver::default();

    assert_eq!(
        fixture.create_type(None, &context("")).unwrap(),
        Type::Mixed
    );
}

/// PHP has no limit for the nesting of a type. A thread's stack has one.
#[test]
fn a_type_can_be_nested_deeply() {
    let depth = 1000;
    let text = format!("{}int{}", "list<".repeat(depth), ">".repeat(depth));

    let ty = TypeResolver::default().resolve(&text, None).unwrap();

    assert_eq!(text, ty.to_string());
}
