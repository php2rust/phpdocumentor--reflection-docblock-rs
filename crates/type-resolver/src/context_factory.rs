//! Port of `phpDocumentor\Reflection\Types\ContextFactory`: the
//! [`Context`] of a class, read from the `namespace` and `use` statements
//! of its source file.
//!
//! PHP reads the file with `token_get_all()`. Here mago-syntax's lexer
//! makes the tokens, and [`php_tokens`] gives them PHP's token kinds as far
//! as this class looks at them.
//!
//! Upstream: phpdocumentor/type-resolver src/Types/ContextFactory.php

use std::fs;
use std::path::PathBuf;

use mago_database::file::FileId;
use mago_syntax::lexer::Lexer;
use mago_syntax::settings::LexerSettings;
use mago_syntax::token::TokenKind;
use mago_syntax_core::input::Input;
use php2rs_compatibility_tools::value::Thrown;

use crate::Context;

/// `ContextFactory::T_LITERAL_END_OF_USE`.
const T_LITERAL_END_OF_USE: &str = ";";
/// `ContextFactory::T_LITERAL_USE_SEPARATOR`.
const T_LITERAL_USE_SEPARATOR: &str = ",";

/// A `ReflectionClass`, as far as `ContextFactory` reads it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReflectionClass {
    /// `getNamespaceName()`.
    pub namespace_name: String,
    /// `getFileName()`: `None` for an internal class or a class made by
    /// `eval()` (PHP's `false`, or a file name that does not exist).
    pub file_name: Option<PathBuf>,
}

/// The `Reflector` that `createFromReflector()` takes. A member is given
/// by its declaring class, the only part of it that is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reflector {
    /// A `ReflectionClass`.
    Class(ReflectionClass),
    /// A `ReflectionParameter`: its name and its declaring class (`None`
    /// for a parameter of a function outside a class).
    Parameter {
        /// `getName()`.
        name: String,
        /// `getDeclaringClass()`.
        declaring_class: Option<ReflectionClass>,
    },
    /// A `ReflectionMethod`, by its declaring class.
    Method(ReflectionClass),
    /// A `ReflectionProperty`, by its declaring class.
    Property(ReflectionClass),
    /// A `ReflectionClassConstant`, by its declaring class.
    ClassConstant(ReflectionClass),
}

/// `Types\ContextFactory`: the [`Context`] of a class, read from the
/// `namespace` and `use` statements of its source file.
#[derive(Debug, Clone, Copy, Default)]
pub struct ContextFactory;

impl ContextFactory {
    /// `new ContextFactory()`.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// `createFromReflector($reflector)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` for a parameter without a declaring
    /// class; a `RuntimeException` when the class's file cannot be read.
    pub fn create_from_reflector(self, reflector: &Reflector) -> Result<Context, Thrown> {
        match reflector {
            Reflector::Class(class)
            | Reflector::Method(class)
            | Reflector::Property(class)
            | Reflector::ClassConstant(class) => self.create_from_reflection_class(class),
            Reflector::Parameter {
                name,
                declaring_class,
            } => {
                let Some(class) = declaring_class else {
                    return Err(Thrown::new(
                        "InvalidArgumentException",
                        format!("Unable to get class of {name}"),
                        0,
                    ));
                };
                self.create_from_reflection_class(class)
            }
        }
    }

    /// `createFromReflectionClass($class)`.
    fn create_from_reflection_class(self, class: &ReflectionClass) -> Result<Context, Thrown> {
        let namespace = &class.namespace_name;
        if let Some(file_name) = class.file_name.as_ref().filter(|path| path.exists()) {
            let Ok(contents) = fs::read(file_name) else {
                return Err(Thrown::new(
                    "RuntimeException",
                    format!("Unable to read file \"{}\"", file_name.display()),
                    0,
                ));
            };
            return Ok(self.create_for_namespace(namespace, &contents));
        }
        Ok(Context::new(namespace, Vec::new()))
    }

    /// `createForNamespace($namespace, $fileContents)`: the `use`
    /// statements of `namespace` in the file.
    #[must_use]
    #[expect(
        clippy::unused_self,
        reason = "upstream's instance method; the factory has no state"
    )]
    pub fn create_for_namespace(self, namespace: &str, file_contents: &[u8]) -> Context {
        let namespace = namespace.trim_matches('\\');
        let mut use_statements: Vec<(String, String)> = Vec::new();
        let mut current_namespace = String::new();
        let mut tokens = Tokens::new(php_tokens(file_contents));

        while let Some(current_token) = tokens.current() {
            match current_token {
                Tok::Namespace => current_namespace = Self::parse_namespace(&mut tokens),
                Tok::Class | Tok::Trait => {
                    // Fast-forward the iterator through the class so that any
                    // T_USE tokens found within are skipped - these are not
                    // valid namespace use statements so should be ignored.
                    let mut brace_level = 0_i64;
                    let mut first_brace_found = false;
                    while let Some(current_token) = tokens.current() {
                        if brace_level <= 0 && first_brace_found {
                            break;
                        }
                        if matches!(current_token, Tok::OpenBrace | Tok::DollarOpenBrace) {
                            first_brace_found = true;
                            brace_level += 1;
                        }
                        if matches!(current_token, Tok::Char(c) if c == "}") {
                            brace_level -= 1;
                        }
                        tokens.next();
                    }
                }
                Tok::Use if current_namespace == namespace => {
                    // `$useStatements += ...`: an alias that is already
                    // there keeps its first value.
                    for (alias, name) in Self::parse_use_statement(&mut tokens) {
                        if !use_statements.iter().any(|(known, _)| *known == alias) {
                            use_statements.push((alias, name));
                        }
                    }
                }
                _ => {}
            }
            tokens.next();
        }

        Context::new(namespace, use_statements)
    }

    /// `parseNamespace($tokens)`.
    fn parse_namespace(tokens: &mut Tokens) -> String {
        // skip to the first string or namespace separator
        Self::skip_to_next_string_or_namespace_separator(tokens);

        let mut name = String::new();
        while let Some(Tok::String(text) | Tok::NsSeparator(text) | Tok::NameQualified(text)) =
            tokens.current()
        {
            name.push_str(&text);
            tokens.next();
        }
        name
    }

    /// `parseUseStatement($tokens)`.
    fn parse_use_statement(tokens: &mut Tokens) -> Vec<(String, String)> {
        let mut uses: Vec<(String, String)> = Vec::new();

        while tokens.valid() {
            Self::skip_to_next_string_or_namespace_separator(tokens);

            for (alias, name) in Self::extract_use_statements(tokens) {
                if !uses.iter().any(|(known, _)| *known == alias) {
                    uses.push((alias, name));
                }
            }
            if matches!(tokens.current(), Some(Tok::Char(c)) if c == T_LITERAL_END_OF_USE) {
                return uses;
            }
        }
        uses
    }

    /// `skipToNextStringOrNamespaceSeparator($tokens)`.
    fn skip_to_next_string_or_namespace_separator(tokens: &mut Tokens) {
        while let Some(current_token) = tokens.current() {
            if matches!(
                current_token,
                Tok::String(_)
                    | Tok::NsSeparator(_)
                    | Tok::NameQualified(_)
                    | Tok::NameFullyQualified(_)
            ) {
                break;
            }
            tokens.next();
        }
    }

    /// `extractUseStatements($tokens)`.
    fn extract_use_statements(tokens: &mut Tokens) -> Vec<(String, String)> {
        let mut extracted_use_statements: Vec<(String, String)> = Vec::new();
        let mut grouped_ns = String::new();
        let mut current_ns = String::new();
        let mut current_alias = String::new();
        let mut state = State::Start;

        while let Some(current_token) = tokens.current() {
            match state {
                State::Start => match current_token {
                    Tok::String(value) | Tok::NsSeparator(value) => {
                        current_ns.push_str(&value);
                        current_alias = value;
                    }
                    Tok::NameQualified(value) | Tok::NameFullyQualified(value) => {
                        current_ns.push_str(&value);
                        value
                            .rfind('\\')
                            .map_or(value.as_str(), |position| &value[position + 1..])
                            .clone_into(&mut current_alias);
                    }
                    Tok::OpenBrace => {
                        state = State::Grouped;
                        grouped_ns.clone_from(&current_ns);
                    }
                    Tok::As => state = State::StartAlias,
                    Tok::Char(c) if c == T_LITERAL_USE_SEPARATOR || c == T_LITERAL_END_OF_USE => {
                        state = State::End;
                    }
                    _ => {}
                },
                State::StartAlias => match current_token {
                    Tok::String(value) => current_alias = value,
                    Tok::Char(c) if c == T_LITERAL_USE_SEPARATOR || c == T_LITERAL_END_OF_USE => {
                        state = State::End;
                    }
                    _ => {}
                },
                State::Grouped => match current_token {
                    Tok::String(value) | Tok::NsSeparator(value) => {
                        current_ns.push_str(&value);
                        current_alias = value;
                    }
                    Tok::As => state = State::GroupedAlias,
                    Tok::Char(c) if c == T_LITERAL_USE_SEPARATOR => {
                        set(
                            &mut extracted_use_statements,
                            &current_alias,
                            current_ns.clone(),
                        );
                        current_ns.clone_from(&grouped_ns);
                        current_alias = String::new();
                    }
                    Tok::Char(c) if c == T_LITERAL_END_OF_USE => state = State::End,
                    _ => {}
                },
                State::GroupedAlias => match current_token {
                    Tok::String(value) => current_alias = value,
                    Tok::Char(c) if c == T_LITERAL_USE_SEPARATOR => {
                        state = State::Grouped;
                        set(
                            &mut extracted_use_statements,
                            &current_alias,
                            current_ns.clone(),
                        );
                        current_ns.clone_from(&grouped_ns);
                        current_alias = String::new();
                    }
                    Tok::Char(c) if c == T_LITERAL_END_OF_USE => state = State::End,
                    _ => {}
                },
                State::End => {}
            }

            if state == State::End {
                break;
            }

            tokens.next();
        }

        if grouped_ns != current_ns {
            set(&mut extracted_use_statements, &current_alias, current_ns);
        }
        extracted_use_statements
    }
}

/// `$array[$key] = $value` on an ordered list of entries.
fn set(entries: &mut Vec<(String, String)>, key: &str, value: String) {
    if let Some(entry) = entries.iter_mut().find(|(known, _)| known == key) {
        entry.1 = value;
    } else {
        entries.push((key.to_owned(), value));
    }
}

/// The states of `extractUseStatements()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Start,
    StartAlias,
    Grouped,
    GroupedAlias,
    End,
}

/// A PHP token, as far as `ContextFactory` tells them apart.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok {
    /// `T_NAMESPACE`
    Namespace,
    /// `T_CLASS`
    Class,
    /// `T_TRAIT`
    Trait,
    /// `T_USE`
    Use,
    /// `T_AS`
    As,
    /// `T_STRING`
    String(String),
    /// `T_NS_SEPARATOR`
    NsSeparator(String),
    /// `T_NAME_QUALIFIED`
    NameQualified(String),
    /// `T_NAME_FULLY_QUALIFIED`
    NameFullyQualified(String),
    /// `'{'` or `T_CURLY_OPEN`: the class scan and the `use` scan treat
    /// them the same.
    OpenBrace,
    /// `T_DOLLAR_OPEN_CURLY_BRACES`: only the class scan looks at it.
    DollarOpenBrace,
    /// A one-character token (`'}'`, `','`, `';'`, ...).
    Char(String),
    /// Any other token.
    Other,
}

/// The `ArrayIterator` over the tokens.
struct Tokens {
    tokens: Vec<Tok>,
    position: usize,
}

impl Tokens {
    const fn new(tokens: Vec<Tok>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    /// `valid()`.
    const fn valid(&self) -> bool {
        self.position < self.tokens.len()
    }

    /// `current()`: `None` when not `valid()`.
    fn current(&self) -> Option<Tok> {
        self.tokens.get(self.position).cloned()
    }

    /// `next()`.
    const fn next(&mut self) {
        self.position += 1;
    }
}

/// `token_get_all($source)`, with PHP's token kinds as far as
/// `ContextFactory` tells them apart.
///
/// mago-syntax names some tokens that PHP's lexer gives as `T_STRING`
/// (`self`, `parent`, `true`, `false`, `null`, `from`, a keyword after
/// `->`), and gives `{` for PHP's `T_CURLY_OPEN`; these are mapped back.
/// At a lexer error the tokens end (PHP's tokenizer goes on).
fn php_tokens(source: &[u8]) -> Vec<Tok> {
    let mut raw = Vec::new();
    let mut lexer = Lexer::new(Input::new(FileId::zero(), source), LexerSettings::default());
    while let Some(Ok(token)) = lexer.advance() {
        raw.push((
            token.kind,
            String::from_utf8_lossy(token.value).into_owned(),
        ));
    }

    let mut tokens = Vec::with_capacity(raw.len());
    let mut after_object_operator = false;
    for (index, (kind, value)) in raw.iter().enumerate() {
        let next = raw.get(index + 1).map(|(kind, _)| *kind);
        let next_significant = raw[index + 1..]
            .iter()
            .find(|(kind, _)| !kind.is_trivia())
            .map(|(kind, _)| *kind);
        let token = if after_object_operator && is_label(*kind) {
            // PHP's lexer gives any label after `->` as `T_STRING`.
            Tok::String(value.clone())
        } else {
            php_token(*kind, value, next, next_significant)
        };
        if !kind.is_trivia() {
            after_object_operator = matches!(
                kind,
                TokenKind::MinusGreaterThan | TokenKind::QuestionMinusGreaterThan
            );
        }
        tokens.push(token);
    }
    tokens
}

/// The PHP token of one mago-syntax token.
fn php_token(
    kind: TokenKind,
    value: &str,
    next: Option<TokenKind>,
    next_significant: Option<TokenKind>,
) -> Tok {
    match kind {
        TokenKind::Namespace => Tok::Namespace,
        TokenKind::Class => Tok::Class,
        TokenKind::Trait => Tok::Trait,
        TokenKind::Use => Tok::Use,
        TokenKind::As => Tok::As,
        TokenKind::Identifier
        | TokenKind::Self_
        | TokenKind::Parent
        | TokenKind::True
        | TokenKind::False
        | TokenKind::Null
        | TokenKind::From => Tok::String(value.to_owned()),
        // `enum` is `T_ENUM` only before whitespace and a name.
        TokenKind::Enum
            if !(next == Some(TokenKind::Whitespace) && next_significant.is_some_and(is_label)) =>
        {
            Tok::String(value.to_owned())
        }
        TokenKind::NamespaceSeparator => Tok::NsSeparator(value.to_owned()),
        // `namespace\Foo` is `T_NAME_RELATIVE`.
        TokenKind::QualifiedIdentifier
            if value
                .get(..10)
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case("namespace\\")) =>
        {
            Tok::Other
        }
        TokenKind::QualifiedIdentifier => Tok::NameQualified(value.to_owned()),
        TokenKind::FullyQualifiedIdentifier => Tok::NameFullyQualified(value.to_owned()),
        TokenKind::LeftBrace => Tok::OpenBrace,
        TokenKind::DollarLeftBrace => Tok::DollarOpenBrace,
        TokenKind::RightBrace
        | TokenKind::Comma
        | TokenKind::Semicolon
        | TokenKind::LeftParenthesis
        | TokenKind::RightParenthesis => Tok::Char(value.to_owned()),
        _ => Tok::Other,
    }
}

/// A name or a keyword: what PHP's lexer gives as `T_STRING` after `->`.
const fn is_label(kind: TokenKind) -> bool {
    kind.is_identifier_maybe_reserved()
        || matches!(
            kind,
            TokenKind::Self_
                | TokenKind::Parent
                | TokenKind::True
                | TokenKind::False
                | TokenKind::Null
                | TokenKind::From
        )
}
