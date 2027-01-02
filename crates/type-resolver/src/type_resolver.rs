//! Port of `phpDocumentor\Reflection\TypeResolver`: a PHPDoc type
//! expression parsed by `phpstan/phpdoc-parser` and made into a [`Type`].
//!
//! `Deprecation::trigger()` for a legacy nullable type (`?A|B`) does
//! nothing here: doctrine/deprecations is not ported, and by default it
//! does not report anything either.
//!
//! Upstream: phpdocumentor/type-resolver src/TypeResolver.php

use std::collections::HashMap;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_compatibility_tools::value::numeric::{string_to_float, string_to_int};
use php2rs_doctrine_deprecations::Deprecation;
use php2rs_phpstan_phpdoc_parser::ParserConfig;
use php2rs_phpstan_phpdoc_parser::ast::const_expr::ConstExprNode;
use php2rs_phpstan_phpdoc_parser::ast::types::{
    ArrayShapeKind, CallableTypeNode, ConstTypeNode, GenericTypeNode, TypeNode,
};
use php2rs_phpstan_phpdoc_parser::lexer::{Lexer, TokenKind};
use php2rs_phpstan_phpdoc_parser::parser::{ConstExprParser, TokenIterator, TypeParser};

use crate::stack::with_room;
use crate::types::{
    Callable, CallableParameter, Conditional, ConditionalForParameter, ListTypes, ParameterFlags,
    ShapeItem,
};
use crate::{Context, FqsenResolver, Type};

/// A keyword's value object: `new $className()`.
pub type KeywordConstructor = fn() -> Type;

/// The keywords that `TypeResolver` knows, with the value object each
/// one makes.
const KEYWORDS: &[(&str, KeywordConstructor)] = &[
    ("string", || Type::String),
    ("class-string", || Type::ClassString(None)),
    ("interface-string", || Type::InterfaceString(None)),
    ("html-escaped-string", || Type::HtmlEscapedString),
    ("lowercase-string", || Type::LowercaseString),
    ("non-empty-lowercase-string", || {
        Type::NonEmptyLowercaseString
    }),
    ("non-empty-string", || Type::NonEmptyString),
    ("numeric-string", || Type::NumericString),
    ("non-decimal-int-string", || Type::NonDecimalIntString),
    ("decimal-int-string", || Type::DecimalIntString),
    ("numeric", || Type::Numeric),
    ("trait-string", || Type::TraitString(None)),
    ("enum-string", || Type::EnumString(None)),
    ("int", || Type::Integer),
    ("integer", || Type::Integer),
    ("positive-int", || Type::PositiveInteger),
    ("negative-int", || Type::NegativeInteger),
    ("bool", || Type::Boolean),
    ("boolean", || Type::Boolean),
    ("real", || Type::Float),
    ("float", || Type::Float),
    ("double", || Type::Float),
    ("object", || Type::Object(None)),
    ("mixed", || Type::Mixed),
    ("array", || Type::Array(ListTypes::default())),
    ("callable-array", || Type::CallableArray),
    ("array-key", || Type::ArrayKey),
    ("non-empty-array", || {
        Type::NonEmptyArray(ListTypes::default())
    }),
    ("resource", || Type::Resource),
    ("open-resource", || Type::OpenResource),
    ("closed-resource", || Type::ClosedResource),
    ("void", || Type::Void),
    ("null", || Type::Null),
    ("scalar", || Type::Scalar),
    ("callback", || Type::Callable(Callable::default())),
    ("callable", || Type::Callable(Callable::default())),
    ("callable-string", || Type::CallableString),
    ("false", || Type::False),
    ("true", || Type::True),
    ("literal-string", || Type::LiteralString),
    ("self", || Type::SelfType(Vec::new())),
    ("$this", || Type::This),
    ("static", || Type::Static(Vec::new())),
    ("parent", || Type::Parent),
    ("iterable", || Type::Iterable(ListTypes::default())),
    ("never", || Type::Never),
    ("never-return", || Type::NeverReturn),
    ("never-returns", || Type::NeverReturns),
    ("no-return", || Type::NoReturn),
    ("list", || Type::List(None)),
    ("non-empty-list", || Type::NonEmptyList(None)),
    ("non-falsy-string", || Type::NonFalsyString),
    ("truthy-string", || Type::TruthyString),
    ("non-positive-int", || Type::NonPositiveInteger),
    ("non-negative-int", || Type::NonNegativeInteger),
    ("non-zero-int", || Type::NonZeroInteger),
];

fn runtime_exception(message: String) -> Thrown {
    Thrown::new("RuntimeException", message, 0)
}

/// `TypeResolver`: a PHPDoc type expression parsed by `phpstan/phpdoc-parser`
/// and made into a [`Type`].
#[derive(Debug, Clone)]
pub struct TypeResolver {
    keywords: HashMap<String, KeywordConstructor>,
    fqsen_resolver: FqsenResolver,
    type_parser: TypeParser,
    lexer: Lexer,
}

impl Default for TypeResolver {
    fn default() -> Self {
        Self::new(None)
    }
}

impl TypeResolver {
    /// `new TypeResolver($fqsenResolver)`.
    #[must_use]
    pub fn new(fqsen_resolver: Option<FqsenResolver>) -> Self {
        let config = ParserConfig::default();
        Self {
            keywords: KEYWORDS
                .iter()
                .map(|&(keyword, constructor)| (keyword.to_owned(), constructor))
                .collect(),
            fqsen_resolver: fqsen_resolver.unwrap_or_default(),
            type_parser: TypeParser::new(config, ConstExprParser::new(config)),
            lexer: Lexer::new(config),
        }
    }

    /// `resolve($type, $context)`: the type for a relative or absolute
    /// type expression, with class names made fully qualified with the
    /// namespace and aliases of the context.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` for an empty type or an invalid class
    /// name, a `RuntimeException` for a type that does not parse or that
    /// this library does not support.
    pub fn resolve(&self, ty: &str, context: Option<&Context>) -> Result<Type, Thrown> {
        let ty = php_trim(ty);
        if ty.is_empty() || ty == "0" {
            return Err(Thrown::new(
                "InvalidArgumentException",
                format!("Attempted to resolve \"{ty}\" but it appears to be empty"),
                0,
            ));
        }
        let root = Context::default();
        let context = context.unwrap_or(&root);

        let mut tokens = TokenIterator::new(self.lexer.tokenize(ty), 0);
        let ast = self
            .type_parser
            .parse(&mut tokens)
            .map_err(|e| runtime_exception(e.get_message().to_owned()))?;
        let ty = self.create_type(Some(&ast), context)?;

        if tokens.is_current_token_type(&[TokenKind::Union, TokenKind::Intersection]) {
            Deprecation::trigger(
                "phpdocumentor/type-resolver",
                "https://github.com/phpDocumentor/TypeResolver/issues/184",
                "Legacy nullable type detected, please update your code as
                you are using nullable types in a docblock. support is removed in v2.0.0",
            )?;
        }

        Ok(ty)
    }

    /// `createType($type, $context)`.
    ///
    /// # Errors
    ///
    /// As [`TypeResolver::resolve()`].
    pub fn create_type(&self, ty: Option<&TypeNode>, context: &Context) -> Result<Type, Thrown> {
        let Some(ty) = ty else {
            return Ok(Type::Mixed);
        };
        with_room(|| self.create(ty, context))
    }

    fn create(&self, ty: &TypeNode, context: &Context) -> Result<Type, Thrown> {
        Ok(match ty {
            TypeNode::Array(node) => {
                Type::array(Some(self.create_type(Some(&node.r#type), context)?), None)
            }
            TypeNode::ArrayShape(node) => match node.kind {
                ArrayShapeKind::Array => Type::ArrayShape(
                    node.items
                        .iter()
                        .map(|item| {
                            let key = item.key_name.as_ref().map(ToString::to_string);
                            let value = self.create_type(Some(&item.value_type), context)?;
                            Ok(ShapeItem::new(key.as_deref(), Some(value), item.optional))
                        })
                        .collect::<Result<_, Thrown>>()?,
                ),
                ArrayShapeKind::List => Type::ListShape(
                    node.items
                        .iter()
                        .map(|item| {
                            let value = self.create_type(Some(&item.value_type), context)?;
                            Ok(ShapeItem::new(None, Some(value), item.optional))
                        })
                        .collect::<Result<_, Thrown>>()?,
                ),
                ArrayShapeKind::NonEmptyArray | ArrayShapeKind::NonEmptyList => {
                    return Err(runtime_exception("Unsupported array shape kind".to_owned()));
                }
            },
            TypeNode::ObjectShape(node) => Type::ObjectShape(
                node.items
                    .iter()
                    .map(|item| {
                        let key = item.key_name.to_string();
                        let value = self.create_type(Some(&item.value_type), context)?;
                        Ok(ShapeItem::new(Some(&key), Some(value), item.optional))
                    })
                    .collect::<Result<_, Thrown>>()?,
            ),
            TypeNode::Callable(node) => self.create_from_callable(node, context)?,
            TypeNode::Const(node) => self.create_from_const(node, context)?,
            TypeNode::Generic(node) => self.create_from_generic(node, context)?,
            TypeNode::Identifier(node) => self.resolve_single_type(&node.name, context)?,
            TypeNode::Intersection(node) => {
                Type::intersection(self.create_aggregated_parts(&node.types, context)?)
            }
            TypeNode::Nullable(node) => {
                Type::nullable(self.create_type(Some(&node.r#type), context)?)
            }
            TypeNode::Union(node) => {
                Type::compound(self.create_aggregated_parts(&node.types, context)?)
            }
            TypeNode::This(_) => Type::This,
            TypeNode::Conditional(node) => Type::Conditional(Conditional {
                negated: node.negated,
                subject_type: Box::new(self.create_type(Some(&node.subject_type), context)?),
                target_type: Box::new(self.create_type(Some(&node.target_type), context)?),
                if_type: Box::new(self.create_type(Some(&node.r#if), context)?),
                else_type: Box::new(self.create_type(Some(&node.r#else), context)?),
            }),
            TypeNode::ConditionalForParameter(node) => {
                Type::ConditionalForParameter(ConditionalForParameter {
                    negated: node.negated,
                    parameter_name: node.parameter_name.get(1..).unwrap_or_default().to_owned(),
                    target_type: Box::new(self.create_type(Some(&node.target_type), context)?),
                    if_type: Box::new(self.create_type(Some(&node.r#if), context)?),
                    else_type: Box::new(self.create_type(Some(&node.r#else), context)?),
                })
            }
            TypeNode::OffsetAccess(node) => Type::OffsetAccess {
                ty: Box::new(self.create_type(Some(&node.r#type), context)?),
                offset: Box::new(self.create_type(Some(&node.offset), context)?),
            },
            _ => Type::Mixed,
        })
    }

    /// The parts of a union or intersection: a union or intersection
    /// inside is kept as an `Expression`.
    fn create_aggregated_parts(
        &self,
        nodes: &[TypeNode],
        context: &Context,
    ) -> Result<Vec<Type>, Thrown> {
        nodes
            .iter()
            .map(|node| {
                let ty = self.create_type(Some(node), context)?;
                Ok(if ty.is_aggregated_type() {
                    Type::expression(ty)
                } else {
                    ty
                })
            })
            .collect()
    }

    fn create_from_generic(&self, ty: &GenericTypeNode, context: &Context) -> Result<Type, Thrown> {
        let name = match ty.r#type.as_ref() {
            TypeNode::Identifier(node) => node.name.to_ascii_lowercase(),
            _ => String::new(),
        };
        let first = || self.create_type(ty.generic_types.first(), context);
        let boxed_first = || first().map(Box::new);
        Ok(match name.as_str() {
            "array" => {
                let (value, key) = self.value_and_key(&ty.generic_types, context)?;
                Type::array(value, key)
            }
            "non-empty-array" => {
                let (value, key) = self.value_and_key(&ty.generic_types, context)?;
                Type::non_empty_array(value, key)
            }
            "iterable" => {
                let (value, key) = self.value_and_key(&ty.generic_types, context)?;
                Type::iterable(value, key)
            }
            "class-string" => Type::ClassString(Some(boxed_first()?)),
            "interface-string" => Type::InterfaceString(Some(boxed_first()?)),
            "trait-string" => Type::TraitString(Some(boxed_first()?)),
            "enum-string" => Type::EnumString(Some(boxed_first()?)),
            "list" => Type::list(Some(first()?)),
            "non-empty-list" => Type::non_empty_list(Some(first()?)),
            "int" => {
                let (Some(min), Some(max)) = (ty.generic_types.first(), ty.generic_types.get(1))
                else {
                    return Err(runtime_exception(
                        "int<min,max> has not the correct format".to_owned(),
                    ));
                };
                Type::IntegerRange {
                    min_value: min.to_string(),
                    max_value: max.to_string(),
                }
            }
            "key-of" => Type::KeyOf(boxed_first()?),
            "value-of" => Type::ValueOf(boxed_first()?),
            "properties-of" => Type::PropertiesOf(boxed_first()?),
            "public-properties-of" => Type::PublicPropertiesOf(boxed_first()?),
            "protected-properties-of" => Type::ProtectedPropertiesOf(boxed_first()?),
            "private-properties-of" => Type::PrivatePropertiesOf(boxed_first()?),
            "int-mask" => Type::IntMask(self.create_types(&ty.generic_types, context)?),
            "int-mask-of" => Type::IntMaskOf(boxed_first()?),
            "static" => Type::Static(self.create_types(&ty.generic_types, context)?),
            "self" => Type::SelfType(self.create_types(&ty.generic_types, context)?),
            _ => {
                let main_type = self.create_type(Some(&ty.r#type), context)?;
                let Type::Object(fqsen) = main_type else {
                    return Err(runtime_exception(format!(
                        "{main_type} is an unsupported generic"
                    )));
                };
                Type::generic(fqsen, self.create_types(&ty.generic_types, context)?)?
            }
        })
    }

    /// `...array_reverse($genericTypes)`: `array<V>` has only a value
    /// type, `array<K, V>` a key type too.
    fn value_and_key(
        &self,
        nodes: &[TypeNode],
        context: &Context,
    ) -> Result<(Option<Type>, Option<Type>), Thrown> {
        let mut types = self.create_types(nodes, context)?;
        types.reverse();
        let mut types = types.into_iter();
        Ok((types.next(), types.next()))
    }

    fn create_from_callable(
        &self,
        ty: &CallableTypeNode,
        context: &Context,
    ) -> Result<Type, Thrown> {
        let parameters = ty
            .parameters
            .iter()
            .map(|param| {
                let name = param.parameter_name.trim_matches('$');
                Ok(CallableParameter::new(
                    self.create_type(Some(&param.r#type), context)?,
                    (!param.parameter_name.is_empty()).then_some(name),
                    ParameterFlags {
                        is_reference: param.is_reference,
                        is_variadic: param.is_variadic,
                        is_optional: param.is_optional,
                    },
                ))
            })
            .collect::<Result<_, Thrown>>()?;
        Ok(Type::Callable(Callable::new(
            &ty.identifier.to_string(),
            parameters,
            Some(self.create_type(Some(&ty.return_type), context)?),
        )))
    }

    fn create_from_const(&self, ty: &ConstTypeNode, context: &Context) -> Result<Type, Thrown> {
        Ok(match &ty.const_expr {
            ConstExprNode::Integer(node) => {
                Type::IntegerValue(string_to_int(node.value.as_bytes()))
            }
            ConstExprNode::Float(node) => Type::FloatValue(string_to_float(node.value.as_bytes())),
            ConstExprNode::String(node) => {
                Type::StringValue(node.value.to_string_lossy().into_owned())
            }
            ConstExprNode::ConstFetch(node) => Type::ConstExpression {
                owner: Box::new(self.resolve(&node.class_name, Some(context))?),
                expression: node.name.clone(),
            },
            _ => {
                return Err(runtime_exception(
                    "Unsupported constant type PHPStan\\PhpDocParser\\Ast\\Type\\ConstTypeNode"
                        .to_owned(),
                ));
            }
        })
    }

    /// `resolveSingleType($type, $context)`: a keyword, or a class name.
    fn resolve_single_type(&self, ty: &str, context: &Context) -> Result<Type, Thrown> {
        if let Some(constructor) = self.keywords.get(&ty.to_ascii_lowercase()) {
            return Ok(constructor());
        }
        if ty.starts_with('\\') {
            return Type::object(Some(self.fqsen_resolver.resolve(ty, None)?));
        }
        if !ty.is_empty() {
            return Type::object(Some(self.fqsen_resolver.resolve(ty, Some(context))?));
        }
        Err(runtime_exception(format!(
            "Unable to resolve type \"{ty}\", there is no known method to resolve it"
        )))
    }

    /// `addKeyword($keyword, $typeClassName)`: the keyword makes the
    /// type that `constructor` returns. PHP takes a class name and
    /// checks that the class exists and implements `Type`; a Rust
    /// function that returns a `Type` cannot fail those checks.
    pub fn add_keyword(&mut self, keyword: &str, constructor: KeywordConstructor) {
        self.keywords.insert(keyword.to_owned(), constructor);
    }

    fn create_types(&self, nodes: &[TypeNode], context: &Context) -> Result<Vec<Type>, Thrown> {
        nodes
            .iter()
            .map(|node| self.create_type(Some(node), context))
            .collect()
    }
}

/// PHP's `trim()` with its default characters.
fn php_trim(text: &str) -> &str {
    text.trim_matches([' ', '\t', '\n', '\r', '\0', '\x0B'])
}
