//! Port of the `phpDocumentor\Reflection\Type` value objects: the
//! `Types\*` classes and the `PseudoTypes\*` classes.
//!
//! PHP's class tree is the [`Type`] enum, one variant per concrete class.
//! `instanceof` a parent class is a method: [`Type::is_string_type()`] is
//! `instanceof String_` (true for every string pseudo type),
//! [`Type::is_array_type()`] is `instanceof Array_`, and so on.
//! `instanceof PseudoType` is [`Type::is_pseudo_type()`]. `__toString()`
//! is `Display`.
//!
//! Upstream: phpdocumentor/type-resolver src/Type.php src/PseudoType.php src/Types/AbstractList.php src/Types/AggregatedType.php src/Types/Array_.php src/Types/Boolean.php src/Types/CallableParameter.php src/Types/Callable_.php src/Types/Compound.php src/Types/Expression.php src/Types/Float_.php src/Types/Integer.php src/Types/Intersection.php src/Types/Iterable_.php src/Types/Mixed_.php src/Types/Never_.php src/Types/Null_.php src/Types/Nullable.php src/Types/Object_.php src/Types/Parent_.php src/Types/Resource_.php src/Types/Self_.php src/Types/Static_.php src/Types/String_.php src/Types/This.php src/Types/Void_.php
//! Upstream: phpdocumentor/type-resolver src/PseudoTypes/ArrayKey.php src/PseudoTypes/ArrayShape.php src/PseudoTypes/ArrayShapeItem.php src/PseudoTypes/CallableArray.php src/PseudoTypes/CallableString.php src/PseudoTypes/ClassString.php src/PseudoTypes/ClosedResource.php src/PseudoTypes/Conditional.php src/PseudoTypes/ConditionalForParameter.php src/PseudoTypes/ConstExpression.php src/PseudoTypes/DecimalIntString.php src/PseudoTypes/EnumString.php src/PseudoTypes/False_.php src/PseudoTypes/FloatValue.php src/PseudoTypes/Generic.php src/PseudoTypes/HtmlEscapedString.php src/PseudoTypes/IntMask.php src/PseudoTypes/IntMaskOf.php src/PseudoTypes/IntegerRange.php src/PseudoTypes/IntegerValue.php src/PseudoTypes/InterfaceString.php src/PseudoTypes/KeyOf.php src/PseudoTypes/ListShape.php src/PseudoTypes/ListShapeItem.php src/PseudoTypes/List_.php src/PseudoTypes/LiteralString.php src/PseudoTypes/LowercaseString.php src/PseudoTypes/NegativeInteger.php src/PseudoTypes/NeverReturn.php src/PseudoTypes/NeverReturns.php src/PseudoTypes/NoReturn.php src/PseudoTypes/NonDecimalIntString.php src/PseudoTypes/NonEmptyArray.php src/PseudoTypes/NonEmptyList.php src/PseudoTypes/NonEmptyLowercaseString.php src/PseudoTypes/NonEmptyString.php src/PseudoTypes/NonFalsyString.php src/PseudoTypes/NonNegativeInteger.php src/PseudoTypes/NonPositiveInteger.php src/PseudoTypes/NonZeroInteger.php src/PseudoTypes/NumericString.php src/PseudoTypes/Numeric_.php src/PseudoTypes/ObjectShape.php src/PseudoTypes/ObjectShapeItem.php src/PseudoTypes/OffsetAccess.php src/PseudoTypes/OpenResource.php src/PseudoTypes/PositiveInteger.php src/PseudoTypes/PrivatePropertiesOf.php src/PseudoTypes/PropertiesOf.php src/PseudoTypes/ProtectedPropertiesOf.php src/PseudoTypes/PublicPropertiesOf.php src/PseudoTypes/Scalar.php src/PseudoTypes/ShapeItem.php src/PseudoTypes/StringValue.php src/PseudoTypes/TraitString.php src/PseudoTypes/True_.php src/PseudoTypes/TruthyString.php src/PseudoTypes/ValueOf.php

use std::fmt;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_compatibility_tools::value::numeric::float_to_string;
use php2rs_phpdocumentor_reflection_common::Fqsen;
use php2rs_phpstan_phpdoc_parser::ast::const_expr::{ConstExprStringNode, QuoteType};

use crate::stack::with_room;

/// A type, one variant per PHP class.
#[expect(
    clippy::enum_variant_names,
    reason = "`Self` is a keyword, so `Types\\Self_` is `SelfType`"
)]
#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    // Types\*
    /// `Types\Array_`: `array`, `T[]`, `array<K, V>`.
    Array(ListTypes),
    /// `Types\Boolean`: `bool`.
    Boolean,
    /// `Types\Callable_`.
    Callable(Callable),
    /// `Types\Compound`: a union, `A|B`.
    Compound(Aggregated),
    /// `Types\Expression`: a parenthesized type, `(A|B)`.
    Expression(Box<Self>),
    /// `Types\Float_`: `float`.
    Float,
    /// `Types\Integer`: `int`.
    Integer,
    /// `Types\Intersection`: `A&B`.
    Intersection(Aggregated),
    /// `Types\Iterable_`: `iterable`, `iterable<K, V>`.
    Iterable(ListTypes),
    /// `Types\Mixed_`: `mixed`.
    Mixed,
    /// `Types\Never_`: `never`.
    Never,
    /// `Types\Null_`: `null`.
    Null,
    /// `Types\Nullable`: `?T`.
    Nullable(Box<Self>),
    /// `Types\Object_`: `object`, or a class.
    Object(Option<Fqsen>),
    /// `Types\Parent_`: `parent`.
    Parent,
    /// `Types\Resource_`: `resource`.
    Resource,
    /// `Types\Self_`: `self`, `self<T>`.
    SelfType(Vec<Self>),
    /// `Types\Static_`: `static`, `static<T>`.
    Static(Vec<Self>),
    /// `Types\String_`: `string`.
    String,
    /// `Types\This`: `$this`.
    This,
    /// `Types\Void_`: `void`.
    Void,

    // PseudoTypes\*
    /// `PseudoTypes\ArrayKey`: `array-key`.
    ArrayKey,
    /// `PseudoTypes\ArrayShape`: `array{a: int}`.
    ArrayShape(Vec<ShapeItem>),
    /// `PseudoTypes\CallableArray`: `callable-array`.
    CallableArray,
    /// `PseudoTypes\CallableString`: `callable-string`.
    CallableString,
    /// `PseudoTypes\ClassString`: `class-string`, `class-string<T>`.
    ClassString(Option<Box<Self>>),
    /// `PseudoTypes\ClosedResource`: `closed-resource`.
    ClosedResource,
    /// `PseudoTypes\Conditional`: `(T is U ? A : B)`.
    Conditional(Conditional),
    /// `PseudoTypes\ConditionalForParameter`: `($p is U ? A : B)`.
    ConditionalForParameter(ConditionalForParameter),
    /// `PseudoTypes\ConstExpression`: `Foo::BAR`, `Foo::BAR_*`.
    ConstExpression {
        /// `getOwner()`.
        owner: Box<Self>,
        /// `getExpression()`.
        expression: String,
    },
    /// `PseudoTypes\DecimalIntString`: `decimal-int-string`.
    DecimalIntString,
    /// `PseudoTypes\EnumString`: `enum-string`, `enum-string<T>`.
    EnumString(Option<Box<Self>>),
    /// `PseudoTypes\False_`: `false`.
    False,
    /// `PseudoTypes\FloatValue`: a float literal.
    FloatValue(f64),
    /// `PseudoTypes\Generic`: `Foo<A, B>`.
    Generic {
        /// `getFqsen()`.
        fqsen: Option<Fqsen>,
        /// `getTypes()`.
        types: Vec<Self>,
    },
    /// `PseudoTypes\HtmlEscapedString`: `html-escaped-string`.
    HtmlEscapedString,
    /// `PseudoTypes\IntMask`: `int-mask<1, 2>`.
    IntMask(Vec<Self>),
    /// `PseudoTypes\IntMaskOf`: `int-mask-of<T>`.
    IntMaskOf(Box<Self>),
    /// `PseudoTypes\IntegerRange`: `int<min, max>`.
    IntegerRange {
        /// `getMinValue()`.
        min_value: String,
        /// `getMaxValue()`.
        max_value: String,
    },
    /// `PseudoTypes\IntegerValue`: an integer literal.
    IntegerValue(i64),
    /// `PseudoTypes\InterfaceString`: `interface-string`, `interface-string<T>`.
    InterfaceString(Option<Box<Self>>),
    /// `PseudoTypes\KeyOf`: `key-of<T>`.
    KeyOf(Box<Self>),
    /// `PseudoTypes\ListShape`: `list{int, string}`.
    ListShape(Vec<ShapeItem>),
    /// `PseudoTypes\List_`: `list`, `list<T>`.
    List(Option<Box<Self>>),
    /// `PseudoTypes\LiteralString`: `literal-string`.
    LiteralString,
    /// `PseudoTypes\LowercaseString`: `lowercase-string`.
    LowercaseString,
    /// `PseudoTypes\NegativeInteger`: `negative-int`.
    NegativeInteger,
    /// `PseudoTypes\NeverReturn`: `never-return`.
    NeverReturn,
    /// `PseudoTypes\NeverReturns`: `never-returns`.
    NeverReturns,
    /// `PseudoTypes\NoReturn`: `no-return`.
    NoReturn,
    /// `PseudoTypes\NonDecimalIntString`: `non-decimal-int-string`.
    NonDecimalIntString,
    /// `PseudoTypes\NonEmptyArray`: `non-empty-array`.
    NonEmptyArray(ListTypes),
    /// `PseudoTypes\NonEmptyList`: `non-empty-list`, `non-empty-list<T>`.
    NonEmptyList(Option<Box<Self>>),
    /// `PseudoTypes\NonEmptyLowercaseString`.
    NonEmptyLowercaseString,
    /// `PseudoTypes\NonEmptyString`: `non-empty-string`.
    NonEmptyString,
    /// `PseudoTypes\NonFalsyString`: `non-falsy-string`.
    NonFalsyString,
    /// `PseudoTypes\NonNegativeInteger`: `non-negative-int`.
    NonNegativeInteger,
    /// `PseudoTypes\NonPositiveInteger`: `non-positive-int`.
    NonPositiveInteger,
    /// `PseudoTypes\NonZeroInteger`: `non-zero-int`.
    NonZeroInteger,
    /// `PseudoTypes\NumericString`: `numeric-string`.
    NumericString,
    /// `PseudoTypes\Numeric_`: `numeric`.
    Numeric,
    /// `PseudoTypes\ObjectShape`: `object{a: int}`.
    ObjectShape(Vec<ShapeItem>),
    /// `PseudoTypes\OffsetAccess`: `T[K]`.
    OffsetAccess {
        /// `getType()`.
        ty: Box<Self>,
        /// `getOffset()`.
        offset: Box<Self>,
    },
    /// `PseudoTypes\OpenResource`: `open-resource`.
    OpenResource,
    /// `PseudoTypes\PositiveInteger`: `positive-int`.
    PositiveInteger,
    /// `PseudoTypes\PrivatePropertiesOf`: `private-properties-of<T>`.
    PrivatePropertiesOf(Box<Self>),
    /// `PseudoTypes\PropertiesOf`: `properties-of<T>`.
    PropertiesOf(Box<Self>),
    /// `PseudoTypes\ProtectedPropertiesOf`: `protected-properties-of<T>`.
    ProtectedPropertiesOf(Box<Self>),
    /// `PseudoTypes\PublicPropertiesOf`: `public-properties-of<T>`.
    PublicPropertiesOf(Box<Self>),
    /// `PseudoTypes\Scalar`: `scalar`.
    Scalar,
    /// `PseudoTypes\StringValue`: a string literal.
    StringValue(String),
    /// `PseudoTypes\TraitString`: `trait-string`, `trait-string<T>`.
    TraitString(Option<Box<Self>>),
    /// `PseudoTypes\True_`: `true`.
    True,
    /// `PseudoTypes\TruthyString`: `truthy-string`.
    TruthyString,
    /// `PseudoTypes\ValueOf`: `value-of<T>`.
    ValueOf(Box<Self>),
}

/// The `$valueType` and `$keyType` of an `AbstractList`, as given to the
/// constructor (`null` is `None`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListTypes {
    /// `getOriginalValueType()`.
    pub value_type: Option<Box<Type>>,
    /// `getOriginalKeyType()`.
    pub key_type: Option<Box<Type>>,
}

impl ListTypes {
    /// `new X($valueType, $keyType)`.
    #[must_use]
    pub fn new(value_type: Option<Type>, key_type: Option<Type>) -> Self {
        Self {
            value_type: value_type.map(Box::new),
            key_type: key_type.map(Box::new),
        }
    }
}

/// The types of an `AggregatedType` (`Compound`, `Intersection`):
/// flattened and without duplicates.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Aggregated {
    types: Vec<Type>,
}

impl Aggregated {
    /// The types, in order.
    #[must_use]
    pub fn types(&self) -> &[Type] {
        &self.types
    }
}

/// `get($index)`.
#[must_use]
pub fn aggregated_get(types: &[Type], index: i64) -> Option<&Type> {
    usize::try_from(index).ok().and_then(|i| types.get(i))
}

/// `contains($type)`: a type with the same string form.
#[must_use]
pub fn aggregated_contains(types: &[Type], ty: &Type) -> bool {
    let wanted = ty.to_string();
    types.iter().any(|part| part.to_string() == wanted)
}

/// `AggregatedType::add()`: a type of the same class (`instanceof
/// static`) adds its parts; a duplicate is left out.
fn aggregated_add(types: &mut Vec<Type>, ty: Type, same_class: fn(&Type) -> Option<&Aggregated>) {
    if let Some(parts) = same_class(&ty) {
        for part in parts.types.clone() {
            aggregated_add(types, part, same_class);
        }
        return;
    }
    if aggregated_contains(types, &ty) {
        return;
    }
    types.push(ty);
}

/// A `ShapeItem` (`ArrayShapeItem`, `ListShapeItem`, `ObjectShapeItem`).
#[derive(Debug, Clone, PartialEq)]
pub struct ShapeItem {
    key: Option<String>,
    value: Type,
    optional: bool,
}

impl ShapeItem {
    /// `new XShapeItem($key, $value, $optional)`; `None` value is `mixed`.
    #[must_use]
    pub fn new(key: Option<&str>, value: Option<Type>, optional: bool) -> Self {
        Self {
            key: key.map(str::to_owned),
            value: value.unwrap_or(Type::Mixed),
            optional,
        }
    }

    /// `getKey()`.
    #[must_use]
    pub fn get_key(&self) -> Option<&str> {
        self.key.as_deref()
    }

    /// `getValue()`.
    #[must_use]
    pub const fn get_value(&self) -> &Type {
        &self.value
    }

    /// `isOptional()`.
    #[must_use]
    pub const fn is_optional(&self) -> bool {
        self.optional
    }
}

impl fmt::Display for ShapeItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.key.as_deref() {
            Some(key) if !key.is_empty() => write!(
                f,
                "{key}{}: {}",
                if self.optional { "?" } else { "" },
                self.value
            ),
            _ => write!(f, "{}", self.value),
        }
    }
}

/// `Types\Callable_`: a `callable` type with its parameters and return type, as
/// in `callable(int): string`.
#[derive(Debug, Clone, PartialEq)]
pub struct Callable {
    identifier: String,
    parameters: Vec<CallableParameter>,
    return_type: Option<Box<Type>>,
}

impl Default for Callable {
    fn default() -> Self {
        Self::new("callable", Vec::new(), None)
    }
}

impl Callable {
    /// `new Callable_($identifier, $parameters, $returnType)`.
    #[must_use]
    pub fn new(
        identifier: &str,
        parameters: Vec<CallableParameter>,
        return_type: Option<Type>,
    ) -> Self {
        Self {
            identifier: identifier.to_owned(),
            parameters,
            return_type: return_type.map(Box::new),
        }
    }

    /// `getIdentifier()`.
    #[must_use]
    pub fn get_identifier(&self) -> &str {
        &self.identifier
    }

    /// `getParameters()`.
    #[must_use]
    pub fn get_parameters(&self) -> &[CallableParameter] {
        &self.parameters
    }

    /// `getReturnType()`.
    #[must_use]
    pub fn get_return_type(&self) -> Option<&Type> {
        self.return_type.as_deref()
    }
}

impl fmt::Display for Callable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.parameters.is_empty() && self.return_type.is_none() {
            return f.write_str(&self.identifier);
        }
        let return_type = match self.return_type.as_deref() {
            Some(ty @ Type::Callable(_)) => format!("({ty})"),
            Some(ty) => ty.to_string(),
            None => String::new(),
        };
        write!(
            f,
            "{}({}): {return_type}",
            self.identifier,
            join(&self.parameters, ", ")
        )
    }
}

/// How a callable parameter is passed: by reference, variadic, optional.
#[expect(
    clippy::struct_excessive_bools,
    reason = "upstream's three independent flags"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ParameterFlags {
    /// `isReference()`.
    pub is_reference: bool,
    /// `isVariadic()`.
    pub is_variadic: bool,
    /// `isOptional()`.
    pub is_optional: bool,
}

/// `Types\CallableParameter`: one parameter of a [`Callable`].
#[derive(Debug, Clone, PartialEq)]
pub struct CallableParameter {
    ty: Type,
    name: Option<String>,
    flags: ParameterFlags,
}

impl CallableParameter {
    /// `new CallableParameter($type, $name, $isReference, $isVariadic,
    /// $isOptional)`.
    #[must_use]
    pub fn new(ty: Type, name: Option<&str>, flags: ParameterFlags) -> Self {
        Self {
            ty,
            name: name.map(str::to_owned),
            flags,
        }
    }

    /// `getName()`.
    #[must_use]
    pub fn get_name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// `getType()`.
    #[must_use]
    pub const fn get_type(&self) -> &Type {
        &self.ty
    }

    /// `isReference()`.
    #[must_use]
    pub const fn is_reference(&self) -> bool {
        self.flags.is_reference
    }

    /// `isVariadic()`.
    #[must_use]
    pub const fn is_variadic(&self) -> bool {
        self.flags.is_variadic
    }

    /// `isOptional()`.
    #[must_use]
    pub const fn is_optional(&self) -> bool {
        self.flags.is_optional
    }
}

impl fmt::Display for CallableParameter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let reference = if self.flags.is_reference { "&" } else { "" };
        let variadic = if self.flags.is_variadic { "..." } else { "" };
        let optional = if self.flags.is_optional { "=" } else { "" };
        let name = self
            .name
            .as_ref()
            .map_or_else(String::new, |name| format!("${name}"));
        let text = format!("{} {reference}{variadic}{name}{optional}", self.ty);
        f.write_str(php_trim(&text))
    }
}

/// PHP's `trim()` with its default characters.
fn php_trim(text: &str) -> &str {
    text.trim_matches([' ', '\t', '\n', '\r', '\0', '\x0B'])
}

/// `PseudoTypes\Conditional`: a conditional type, as in `(T is string ? int :
/// bool)`.
#[derive(Debug, Clone, PartialEq)]
pub struct Conditional {
    /// `isNegated()`.
    pub negated: bool,
    /// `getSubjectType()`.
    pub subject_type: Box<Type>,
    /// `getTargetType()`.
    pub target_type: Box<Type>,
    /// `getIf()`.
    pub if_type: Box<Type>,
    /// `getElse()`.
    pub else_type: Box<Type>,
}

/// `PseudoTypes\ConditionalForParameter`: a conditional type on a parameter, as
/// in `($as is string ? int : bool)`.
#[derive(Debug, Clone, PartialEq)]
pub struct ConditionalForParameter {
    /// `isNegated()`.
    pub negated: bool,
    /// `getParameterName()`, without the `$`.
    pub parameter_name: String,
    /// `getTargetType()`.
    pub target_type: Box<Type>,
    /// `getIf()`.
    pub if_type: Box<Type>,
    /// `getElse()`.
    pub else_type: Box<Type>,
}

/// `implode($glue, $items)` of displayable items.
fn join<T: fmt::Display>(items: &[T], glue: &str) -> String {
    items
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(glue)
}

/// `preg_match('/[^\w\\\\]/', $string)`: a byte that is not a word
/// character or a backslash.
fn has_non_word(string: &str) -> bool {
    string
        .bytes()
        .any(|b| !(b.is_ascii_alphanumeric() || b == b'_' || b == b'\\'))
}

fn boxed(ty: Option<Type>) -> Option<Box<Type>> {
    ty.map(Box::new)
}

impl Type {
    /// `new Compound($types)`: unions are flattened, duplicates (same
    /// string form) left out.
    #[must_use]
    pub fn compound(types: Vec<Self>) -> Self {
        let mut parts = Vec::new();
        for ty in types {
            aggregated_add(&mut parts, ty, |t| match t {
                Self::Compound(a) => Some(a),
                _ => None,
            });
        }
        Self::Compound(Aggregated { types: parts })
    }

    /// `new Intersection($types)`: intersections are flattened,
    /// duplicates left out.
    #[must_use]
    pub fn intersection(types: Vec<Self>) -> Self {
        let mut parts = Vec::new();
        for ty in types {
            aggregated_add(&mut parts, ty, |t| match t {
                Self::Intersection(a) => Some(a),
                _ => None,
            });
        }
        Self::Intersection(Aggregated { types: parts })
    }

    /// `new Array_($valueType, $keyType)`.
    #[must_use]
    pub fn array(value_type: Option<Self>, key_type: Option<Self>) -> Self {
        Self::Array(ListTypes::new(value_type, key_type))
    }

    /// `new Iterable_($valueType, $keyType)`.
    #[must_use]
    pub fn iterable(value_type: Option<Self>, key_type: Option<Self>) -> Self {
        Self::Iterable(ListTypes::new(value_type, key_type))
    }

    /// `new NonEmptyArray($valueType, $keyType)`.
    #[must_use]
    pub fn non_empty_array(value_type: Option<Self>, key_type: Option<Self>) -> Self {
        Self::NonEmptyArray(ListTypes::new(value_type, key_type))
    }

    /// `new List_($valueType)`.
    #[must_use]
    pub fn list(value_type: Option<Self>) -> Self {
        Self::List(boxed(value_type))
    }

    /// `new NonEmptyList($valueType)`.
    #[must_use]
    pub fn non_empty_list(value_type: Option<Self>) -> Self {
        Self::NonEmptyList(boxed(value_type))
    }

    /// `new Nullable($realType)`.
    #[must_use]
    pub fn nullable(real_type: Self) -> Self {
        Self::Nullable(Box::new(real_type))
    }

    /// `new Expression($valueType)`.
    #[must_use]
    pub fn expression(value_type: Self) -> Self {
        Self::Expression(Box::new(value_type))
    }

    /// `new Object_($fqsen)`.
    ///
    /// # Errors
    ///
    /// The `InvalidArgumentException` for an FQSEN of a method,
    /// function, constant or property.
    pub fn object(fqsen: Option<Fqsen>) -> Result<Self, Thrown> {
        let string = fqsen.as_ref().map_or_else(String::new, ToString::to_string);
        if string.contains("::") || string.contains("()") {
            return Err(Thrown::new(
                "InvalidArgumentException",
                format!(
                    "Object types can only refer to a class, interface or trait but a method, function, constant or property was received: {string}"
                ),
                0,
            ));
        }
        Ok(Self::Object(fqsen))
    }

    /// `new Generic($fqsen, $types)`.
    ///
    /// # Errors
    ///
    /// As [`Type::object()`].
    pub fn generic(fqsen: Option<Fqsen>, types: Vec<Self>) -> Result<Self, Thrown> {
        Self::object(fqsen.clone())?;
        Ok(Self::Generic { fqsen, types })
    }

    /// The PHP class of the type.
    #[must_use]
    pub const fn php_class(&self) -> &'static str {
        match self {
            Self::Array(_) => "phpDocumentor\\Reflection\\Types\\Array_",
            Self::Boolean => "phpDocumentor\\Reflection\\Types\\Boolean",
            Self::Callable(_) => "phpDocumentor\\Reflection\\Types\\Callable_",
            Self::Compound(_) => "phpDocumentor\\Reflection\\Types\\Compound",
            Self::Expression(_) => "phpDocumentor\\Reflection\\Types\\Expression",
            Self::Float => "phpDocumentor\\Reflection\\Types\\Float_",
            Self::Integer => "phpDocumentor\\Reflection\\Types\\Integer",
            Self::Intersection(_) => "phpDocumentor\\Reflection\\Types\\Intersection",
            Self::Iterable(_) => "phpDocumentor\\Reflection\\Types\\Iterable_",
            Self::Mixed => "phpDocumentor\\Reflection\\Types\\Mixed_",
            Self::Never => "phpDocumentor\\Reflection\\Types\\Never_",
            Self::Null => "phpDocumentor\\Reflection\\Types\\Null_",
            Self::Nullable(_) => "phpDocumentor\\Reflection\\Types\\Nullable",
            Self::Object(_) => "phpDocumentor\\Reflection\\Types\\Object_",
            Self::Parent => "phpDocumentor\\Reflection\\Types\\Parent_",
            Self::Resource => "phpDocumentor\\Reflection\\Types\\Resource_",
            Self::SelfType(_) => "phpDocumentor\\Reflection\\Types\\Self_",
            Self::Static(_) => "phpDocumentor\\Reflection\\Types\\Static_",
            Self::String => "phpDocumentor\\Reflection\\Types\\String_",
            Self::This => "phpDocumentor\\Reflection\\Types\\This",
            Self::Void => "phpDocumentor\\Reflection\\Types\\Void_",
            Self::ArrayKey => "phpDocumentor\\Reflection\\PseudoTypes\\ArrayKey",
            Self::ArrayShape(_) => "phpDocumentor\\Reflection\\PseudoTypes\\ArrayShape",
            Self::CallableArray => "phpDocumentor\\Reflection\\PseudoTypes\\CallableArray",
            Self::CallableString => "phpDocumentor\\Reflection\\PseudoTypes\\CallableString",
            Self::ClassString(_) => "phpDocumentor\\Reflection\\PseudoTypes\\ClassString",
            Self::ClosedResource => "phpDocumentor\\Reflection\\PseudoTypes\\ClosedResource",
            Self::Conditional(_) => "phpDocumentor\\Reflection\\PseudoTypes\\Conditional",
            Self::ConditionalForParameter(_) => {
                "phpDocumentor\\Reflection\\PseudoTypes\\ConditionalForParameter"
            }
            Self::ConstExpression { .. } => {
                "phpDocumentor\\Reflection\\PseudoTypes\\ConstExpression"
            }
            Self::DecimalIntString => "phpDocumentor\\Reflection\\PseudoTypes\\DecimalIntString",
            Self::EnumString(_) => "phpDocumentor\\Reflection\\PseudoTypes\\EnumString",
            Self::False => "phpDocumentor\\Reflection\\PseudoTypes\\False_",
            Self::FloatValue(_) => "phpDocumentor\\Reflection\\PseudoTypes\\FloatValue",
            Self::Generic { .. } => "phpDocumentor\\Reflection\\PseudoTypes\\Generic",
            Self::HtmlEscapedString => "phpDocumentor\\Reflection\\PseudoTypes\\HtmlEscapedString",
            Self::IntMask(_) => "phpDocumentor\\Reflection\\PseudoTypes\\IntMask",
            Self::IntMaskOf(_) => "phpDocumentor\\Reflection\\PseudoTypes\\IntMaskOf",
            Self::IntegerRange { .. } => "phpDocumentor\\Reflection\\PseudoTypes\\IntegerRange",
            Self::IntegerValue(_) => "phpDocumentor\\Reflection\\PseudoTypes\\IntegerValue",
            Self::InterfaceString(_) => "phpDocumentor\\Reflection\\PseudoTypes\\InterfaceString",
            Self::KeyOf(_) => "phpDocumentor\\Reflection\\PseudoTypes\\KeyOf",
            Self::ListShape(_) => "phpDocumentor\\Reflection\\PseudoTypes\\ListShape",
            Self::List(_) => "phpDocumentor\\Reflection\\PseudoTypes\\List_",
            Self::LiteralString => "phpDocumentor\\Reflection\\PseudoTypes\\LiteralString",
            Self::LowercaseString => "phpDocumentor\\Reflection\\PseudoTypes\\LowercaseString",
            Self::NegativeInteger => "phpDocumentor\\Reflection\\PseudoTypes\\NegativeInteger",
            Self::NeverReturn => "phpDocumentor\\Reflection\\PseudoTypes\\NeverReturn",
            Self::NeverReturns => "phpDocumentor\\Reflection\\PseudoTypes\\NeverReturns",
            Self::NoReturn => "phpDocumentor\\Reflection\\PseudoTypes\\NoReturn",
            Self::NonDecimalIntString => {
                "phpDocumentor\\Reflection\\PseudoTypes\\NonDecimalIntString"
            }
            Self::NonEmptyArray(_) => "phpDocumentor\\Reflection\\PseudoTypes\\NonEmptyArray",
            Self::NonEmptyList(_) => "phpDocumentor\\Reflection\\PseudoTypes\\NonEmptyList",
            Self::NonEmptyLowercaseString => {
                "phpDocumentor\\Reflection\\PseudoTypes\\NonEmptyLowercaseString"
            }
            Self::NonEmptyString => "phpDocumentor\\Reflection\\PseudoTypes\\NonEmptyString",
            Self::NonFalsyString => "phpDocumentor\\Reflection\\PseudoTypes\\NonFalsyString",
            Self::NonNegativeInteger => {
                "phpDocumentor\\Reflection\\PseudoTypes\\NonNegativeInteger"
            }
            Self::NonPositiveInteger => {
                "phpDocumentor\\Reflection\\PseudoTypes\\NonPositiveInteger"
            }
            Self::NonZeroInteger => "phpDocumentor\\Reflection\\PseudoTypes\\NonZeroInteger",
            Self::NumericString => "phpDocumentor\\Reflection\\PseudoTypes\\NumericString",
            Self::Numeric => "phpDocumentor\\Reflection\\PseudoTypes\\Numeric_",
            Self::ObjectShape(_) => "phpDocumentor\\Reflection\\PseudoTypes\\ObjectShape",
            Self::OffsetAccess { .. } => "phpDocumentor\\Reflection\\PseudoTypes\\OffsetAccess",
            Self::OpenResource => "phpDocumentor\\Reflection\\PseudoTypes\\OpenResource",
            Self::PositiveInteger => "phpDocumentor\\Reflection\\PseudoTypes\\PositiveInteger",
            Self::PrivatePropertiesOf(_) => {
                "phpDocumentor\\Reflection\\PseudoTypes\\PrivatePropertiesOf"
            }
            Self::PropertiesOf(_) => "phpDocumentor\\Reflection\\PseudoTypes\\PropertiesOf",
            Self::ProtectedPropertiesOf(_) => {
                "phpDocumentor\\Reflection\\PseudoTypes\\ProtectedPropertiesOf"
            }
            Self::PublicPropertiesOf(_) => {
                "phpDocumentor\\Reflection\\PseudoTypes\\PublicPropertiesOf"
            }
            Self::Scalar => "phpDocumentor\\Reflection\\PseudoTypes\\Scalar",
            Self::StringValue(_) => "phpDocumentor\\Reflection\\PseudoTypes\\StringValue",
            Self::TraitString(_) => "phpDocumentor\\Reflection\\PseudoTypes\\TraitString",
            Self::True => "phpDocumentor\\Reflection\\PseudoTypes\\True_",
            Self::TruthyString => "phpDocumentor\\Reflection\\PseudoTypes\\TruthyString",
            Self::ValueOf(_) => "phpDocumentor\\Reflection\\PseudoTypes\\ValueOf",
        }
    }

    /// `instanceof String_`.
    #[must_use]
    pub const fn is_string_type(&self) -> bool {
        matches!(
            self,
            Self::String
                | Self::CallableString
                | Self::ClassString(_)
                | Self::DecimalIntString
                | Self::EnumString(_)
                | Self::HtmlEscapedString
                | Self::InterfaceString(_)
                | Self::LiteralString
                | Self::LowercaseString
                | Self::NonDecimalIntString
                | Self::NonEmptyLowercaseString
                | Self::NonEmptyString
                | Self::NonFalsyString
                | Self::NumericString
                | Self::StringValue(_)
                | Self::TraitString(_)
                | Self::TruthyString
        )
    }

    /// `instanceof Integer`.
    #[must_use]
    pub const fn is_integer_type(&self) -> bool {
        matches!(
            self,
            Self::Integer
                | Self::IntMask(_)
                | Self::IntMaskOf(_)
                | Self::IntegerRange { .. }
                | Self::IntegerValue(_)
                | Self::NegativeInteger
                | Self::NonNegativeInteger
                | Self::NonPositiveInteger
                | Self::NonZeroInteger
                | Self::PositiveInteger
        )
    }

    /// `instanceof Float_`.
    #[must_use]
    pub const fn is_float_type(&self) -> bool {
        matches!(self, Self::Float | Self::FloatValue(_))
    }

    /// `instanceof Boolean`.
    #[must_use]
    pub const fn is_boolean_type(&self) -> bool {
        matches!(self, Self::Boolean | Self::False | Self::True)
    }

    /// `instanceof Mixed_`.
    #[must_use]
    pub const fn is_mixed_type(&self) -> bool {
        matches!(
            self,
            Self::Mixed
                | Self::Conditional(_)
                | Self::ConditionalForParameter(_)
                | Self::ConstExpression { .. }
                | Self::OffsetAccess { .. }
                | Self::ValueOf(_)
        )
    }

    /// `instanceof Resource_`.
    #[must_use]
    pub const fn is_resource_type(&self) -> bool {
        matches!(
            self,
            Self::Resource | Self::ClosedResource | Self::OpenResource
        )
    }

    /// `instanceof Never_`.
    #[must_use]
    pub const fn is_never_type(&self) -> bool {
        matches!(
            self,
            Self::Never | Self::NeverReturn | Self::NeverReturns | Self::NoReturn
        )
    }

    /// `instanceof Object_`.
    #[must_use]
    pub const fn is_object_type(&self) -> bool {
        matches!(
            self,
            Self::Object(_) | Self::Generic { .. } | Self::ObjectShape(_)
        )
    }

    /// `instanceof Array_`.
    #[must_use]
    pub const fn is_array_type(&self) -> bool {
        matches!(
            self,
            Self::Array(_)
                | Self::ArrayShape(_)
                | Self::CallableArray
                | Self::ListShape(_)
                | Self::List(_)
                | Self::NonEmptyArray(_)
                | Self::NonEmptyList(_)
                | Self::PrivatePropertiesOf(_)
                | Self::PropertiesOf(_)
                | Self::ProtectedPropertiesOf(_)
                | Self::PublicPropertiesOf(_)
        )
    }

    /// `instanceof AbstractList`.
    #[must_use]
    pub const fn is_abstract_list(&self) -> bool {
        self.is_array_type() || matches!(self, Self::Iterable(_))
    }

    /// `instanceof AggregatedType`.
    #[must_use]
    pub const fn is_aggregated_type(&self) -> bool {
        matches!(
            self,
            Self::Compound(_)
                | Self::Intersection(_)
                | Self::ArrayKey
                | Self::KeyOf(_)
                | Self::Numeric
        )
    }

    /// `instanceof PseudoType`.
    #[must_use]
    pub const fn is_pseudo_type(&self) -> bool {
        self.underlying_kind().is_some()
    }

    /// Whether the variant is a pseudo type, as a marker for
    /// [`Type::underlying_type()`].
    const fn underlying_kind(&self) -> Option<()> {
        match self {
            Self::Array(_)
            | Self::Boolean
            | Self::Callable(_)
            | Self::Compound(_)
            | Self::Expression(_)
            | Self::Float
            | Self::Integer
            | Self::Intersection(_)
            | Self::Iterable(_)
            | Self::Mixed
            | Self::Never
            | Self::Null
            | Self::Nullable(_)
            | Self::Object(_)
            | Self::Parent
            | Self::Resource
            | Self::SelfType(_)
            | Self::Static(_)
            | Self::String
            | Self::This
            | Self::Void
            | Self::Generic { .. } => None,
            _ => Some(()),
        }
    }

    /// `underlyingType()` of a pseudo type; `None` for a type that is not
    /// a `PseudoType`.
    #[must_use]
    pub fn underlying_type(&self) -> Option<Self> {
        self.underlying_kind()?;
        Some(match self {
            Self::ArrayKey => Self::compound(vec![Self::String, Self::Integer]),
            Self::ArrayShape(_) | Self::ListShape(_) => {
                Self::array(Some(Self::Mixed), Some(Self::ArrayKey))
            }
            Self::CallableArray => Self::array(Some(Self::Mixed), Some(Self::Integer)),
            Self::Conditional(_)
            | Self::ConditionalForParameter(_)
            | Self::ConstExpression { .. }
            | Self::OffsetAccess { .. }
            | Self::ValueOf(_) => Self::Mixed,
            Self::False | Self::True => Self::Boolean,
            Self::FloatValue(_) => Self::Float,
            Self::KeyOf(_) => Self::ArrayKey,
            Self::List(_) => Self::array(None, None),
            Self::NonEmptyArray(types) => Self::Array(types.clone()),
            Self::NonEmptyList(value) => Self::Array(ListTypes {
                value_type: value.clone(),
                key_type: Some(Box::new(Self::Integer)),
            }),
            Self::NeverReturn | Self::NeverReturns | Self::NoReturn => Self::Never,
            Self::Numeric => Self::compound(vec![Self::NumericString, Self::Integer, Self::Float]),
            Self::ObjectShape(_) => Self::Object(None),
            Self::ClosedResource | Self::OpenResource => Self::Resource,
            Self::PrivatePropertiesOf(_)
            | Self::PropertiesOf(_)
            | Self::ProtectedPropertiesOf(_)
            | Self::PublicPropertiesOf(_) => Self::array(Some(Self::Mixed), Some(Self::String)),
            Self::Scalar => Self::compound(vec![
                Self::String,
                Self::Integer,
                Self::Float,
                Self::Boolean,
            ]),
            ty if ty.is_integer_type() => Self::Integer,
            _ => Self::String,
        })
    }

    /// `getOriginalValueType()` and `getOriginalKeyType()` of an
    /// `AbstractList`; `None` for another type.
    #[must_use]
    pub fn original_list_types(&self) -> Option<(Option<Self>, Option<Self>)> {
        let given = |types: &ListTypes| {
            (
                types.value_type.as_deref().cloned(),
                types.key_type.as_deref().cloned(),
            )
        };
        Some(match self {
            Self::Array(types) | Self::Iterable(types) | Self::NonEmptyArray(types) => given(types),
            Self::List(value) | Self::NonEmptyList(value) => {
                (value.as_deref().cloned(), Some(Self::Integer))
            }
            Self::CallableArray => (Some(Self::Mixed), Some(Self::Integer)),
            Self::ArrayShape(_) | Self::ListShape(_) => (Some(Self::Mixed), Some(Self::ArrayKey)),
            Self::PrivatePropertiesOf(_)
            | Self::PropertiesOf(_)
            | Self::ProtectedPropertiesOf(_)
            | Self::PublicPropertiesOf(_) => (Some(Self::Mixed), Some(Self::String)),
            _ => return None,
        })
    }

    /// `getOriginalValueType()` of an `AbstractList`.
    #[must_use]
    pub fn get_original_value_type(&self) -> Option<Self> {
        self.original_list_types().and_then(|(value, _)| value)
    }

    /// `getOriginalKeyType()` of an `AbstractList`.
    #[must_use]
    pub fn get_original_key_type(&self) -> Option<Self> {
        self.original_list_types().and_then(|(_, key)| key)
    }

    /// `getValueType()` of an `AbstractList`: `mixed` when none was
    /// given; `None` for another type.
    #[must_use]
    pub fn get_value_type(&self) -> Option<Self> {
        self.original_list_types()
            .map(|(value, _)| value.unwrap_or(Self::Mixed))
    }

    /// `getKeyType()` of an `AbstractList`: `string|int` when none was
    /// given; `None` for another type.
    #[must_use]
    pub fn get_key_type(&self) -> Option<Self> {
        self.original_list_types().map(|(_, key)| {
            key.unwrap_or_else(|| Self::compound(vec![Self::String, Self::Integer]))
        })
    }

    /// The types of an `AggregatedType` (`getIterator()`); `None` for
    /// another type. `KeyOf` has none: its constructor does not call the
    /// parent one.
    #[must_use]
    pub fn aggregated_types(&self) -> Option<Vec<Self>> {
        Some(match self {
            Self::Compound(a) | Self::Intersection(a) => a.types.clone(),
            Self::ArrayKey => vec![Self::String, Self::Integer],
            Self::Numeric => vec![Self::NumericString, Self::Integer, Self::Float],
            Self::KeyOf(_) => Vec::new(),
            _ => return None,
        })
    }

    /// `getFqsen()` of an `Object_` (`Generic` too; an `ObjectShape` has
    /// none).
    #[must_use]
    pub const fn get_fqsen(&self) -> Option<&Fqsen> {
        match self {
            Self::Object(fqsen) | Self::Generic { fqsen, .. } => fqsen.as_ref(),
            _ => None,
        }
    }

    /// `$this instanceof $class`, for a class or interface of this
    /// library given by its short name (`String_`, `AbstractList`,
    /// `PseudoType`, `Type`).
    #[must_use]
    pub fn instance_of(&self, class: &str) -> bool {
        match class {
            "Type" => true,
            "PseudoType" => self.is_pseudo_type(),
            "String_" => self.is_string_type(),
            "Integer" => self.is_integer_type(),
            "Float_" => self.is_float_type(),
            "Boolean" => self.is_boolean_type(),
            "Mixed_" => self.is_mixed_type(),
            "Resource_" => self.is_resource_type(),
            "Never_" => self.is_never_type(),
            "Object_" => self.is_object_type(),
            "Array_" => self.is_array_type(),
            "AbstractList" => self.is_abstract_list(),
            "AggregatedType" => self.is_aggregated_type(),
            _ => self
                .php_class()
                .rsplit('\\')
                .next()
                .is_some_and(|short| short == class),
        }
    }
}

/// `'<'.$keyType.', '.$valueType.'>'` and friends of the list types.
fn fmt_list(f: &mut fmt::Formatter<'_>, name: &str, types: &ListTypes) -> fmt::Result {
    match (&types.value_type, &types.key_type) {
        (None, _) => f.write_str(name),
        (Some(value), Some(key)) => write!(f, "{name}<{key}, {value}>"),
        (Some(value), None) => write!(f, "{name}<{value}>"),
    }
}

fn fmt_generic_string(
    f: &mut fmt::Formatter<'_>,
    name: &str,
    generic: Option<&Type>,
) -> fmt::Result {
    match generic {
        None => f.write_str(name),
        Some(ty) => write!(f, "{name}<{ty}>"),
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        with_room(|| self.fmt_type(f))
    }
}

impl Type {
    /// `__toString()`.
    #[expect(
        clippy::too_many_lines,
        reason = "one arm per PHP class's __toString()"
    )]
    fn fmt_type(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Array(types) => {
                let Some(value) = &types.value_type else {
                    return f.write_str("array");
                };
                let value = value.to_string();
                if let Some(key) = &types.key_type {
                    return write!(f, "array<{key}, {value}>");
                }
                if !has_non_word(&value) || value.ends_with("[]") {
                    return write!(f, "{value}[]");
                }
                write!(f, "array<{value}>")
            }
            Self::Boolean => f.write_str("bool"),
            Self::Callable(callable) => write!(f, "{callable}"),
            Self::Compound(a) => f.write_str(&join(&a.types, "|")),
            Self::Intersection(a) => f.write_str(&join(&a.types, "&")),
            Self::Expression(ty) => write!(f, "({ty})"),
            Self::Float => f.write_str("float"),
            Self::Integer => f.write_str("int"),
            Self::Iterable(types) => fmt_list(f, "iterable", types),
            Self::Mixed => f.write_str("mixed"),
            Self::Never => f.write_str("never"),
            Self::Null => f.write_str("null"),
            Self::Nullable(ty) => write!(f, "?{ty}"),
            Self::Object(fqsen) => match fqsen {
                Some(fqsen) => write!(f, "{fqsen}"),
                None => f.write_str("object"),
            },
            Self::Parent => f.write_str("parent"),
            Self::Resource => f.write_str("resource"),
            Self::SelfType(types) if types.is_empty() => f.write_str("self"),
            Self::SelfType(types) => write!(f, "self<{}>", join(types, ", ")),
            Self::Static(types) if types.is_empty() => f.write_str("static"),
            Self::Static(types) => write!(f, "static<{}>", join(types, ", ")),
            Self::String => f.write_str("string"),
            Self::This => f.write_str("$this"),
            Self::Void => f.write_str("void"),
            Self::ArrayKey => f.write_str("array-key"),
            Self::ArrayShape(items) => write!(f, "array{{{}}}", join(items, ", ")),
            Self::CallableArray => f.write_str("callable-array"),
            Self::CallableString => f.write_str("callable-string"),
            Self::ClassString(generic) => fmt_generic_string(f, "class-string", generic.as_deref()),
            Self::ClosedResource => f.write_str("closed-resource"),
            Self::Conditional(c) => write!(
                f,
                "({} {} {} ? {} : {})",
                c.subject_type,
                if c.negated { "is not" } else { "is" },
                c.target_type,
                c.if_type,
                c.else_type
            ),
            Self::ConditionalForParameter(c) => write!(
                f,
                "(${} {} {} ? {} : {})",
                c.parameter_name,
                if c.negated { "is not" } else { "is" },
                c.target_type,
                c.if_type,
                c.else_type
            ),
            Self::ConstExpression { owner, expression } => write!(f, "{owner}::{expression}"),
            Self::DecimalIntString => f.write_str("decimal-int-string"),
            Self::EnumString(generic) => fmt_generic_string(f, "enum-string", generic.as_deref()),
            Self::False => f.write_str("false"),
            Self::FloatValue(value) => f.write_str(&float_to_string(*value)),
            Self::Generic { fqsen, types } => {
                let object = fqsen
                    .as_ref()
                    .map_or_else(|| "object".to_owned(), ToString::to_string);
                write!(f, "{object}<{}>", join(types, ", "))
            }
            Self::HtmlEscapedString => f.write_str("html-escaped-string"),
            Self::IntMask(types) => write!(f, "int-mask<{}>", join(types, ", ")),
            Self::IntMaskOf(ty) => write!(f, "int-mask-of<{ty}>"),
            Self::IntegerRange {
                min_value,
                max_value,
            } => write!(f, "int<{min_value}, {max_value}>"),
            Self::IntegerValue(value) => write!(f, "{value}"),
            Self::InterfaceString(generic) => {
                fmt_generic_string(f, "interface-string", generic.as_deref())
            }
            Self::KeyOf(ty) => write!(f, "key-of<{ty}>"),
            Self::ListShape(items) => write!(f, "list{{{}}}", join(items, ", ")),
            Self::List(value) => fmt_generic_string(f, "list", value.as_deref()),
            Self::LiteralString => f.write_str("literal-string"),
            Self::LowercaseString => f.write_str("lowercase-string"),
            Self::NegativeInteger => f.write_str("negative-int"),
            Self::NeverReturn => f.write_str("never-return"),
            Self::NeverReturns => f.write_str("never-returns"),
            Self::NoReturn => f.write_str("no-return"),
            Self::NonDecimalIntString => f.write_str("non-decimal-int-string"),
            Self::NonEmptyArray(types) => fmt_list(f, "non-empty-array", types),
            Self::NonEmptyList(value) => fmt_generic_string(f, "non-empty-list", value.as_deref()),
            Self::NonEmptyLowercaseString => f.write_str("non-empty-lowercase-string"),
            Self::NonEmptyString => f.write_str("non-empty-string"),
            Self::NonFalsyString => f.write_str("non-falsy-string"),
            Self::NonNegativeInteger => f.write_str("non-negative-int"),
            Self::NonPositiveInteger => f.write_str("non-positive-int"),
            Self::NonZeroInteger => f.write_str("non-zero-int"),
            Self::NumericString => f.write_str("numeric-string"),
            Self::Numeric => f.write_str("numeric"),
            Self::ObjectShape(items) => write!(f, "object{{{}}}", join(items, ", ")),
            Self::OffsetAccess { ty, offset } => match ty.as_ref() {
                Self::Callable(_) | Self::ConstExpression { .. } | Self::Nullable(_) => {
                    write!(f, "({ty})[{offset}]")
                }
                _ => write!(f, "{ty}[{offset}]"),
            },
            Self::OpenResource => f.write_str("open-resource"),
            Self::PositiveInteger => f.write_str("positive-int"),
            Self::PrivatePropertiesOf(ty) => write!(f, "private-properties-of<{ty}>"),
            Self::PropertiesOf(ty) => write!(f, "properties-of<{ty}>"),
            Self::ProtectedPropertiesOf(ty) => write!(f, "protected-properties-of<{ty}>"),
            Self::PublicPropertiesOf(ty) => write!(f, "public-properties-of<{ty}>"),
            Self::Scalar => f.write_str("scalar"),
            Self::StringValue(value) => {
                let node = ConstExprStringNode::new(value.as_str(), QuoteType::DoubleQuoted);
                write!(f, "{node}")
            }
            Self::TraitString(generic) => fmt_generic_string(f, "trait-string", generic.as_deref()),
            Self::True => f.write_str("true"),
            Self::TruthyString => f.write_str("truthy-string"),
            Self::ValueOf(ty) => write!(f, "value-of<{ty}>"),
        }
    }
}
