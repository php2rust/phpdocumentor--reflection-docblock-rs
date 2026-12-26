//! Port of the `phpDocumentor\Reflection\Exception\*` classes. An
//! exception is a [`Thrown`] with the PHP class name.
//!
//! Upstream: phpdocumentor/reflection-docblock src/Exception/CannotCreateTag.php src/Exception/ParserException.php src/Exception/PcreException.php src/Exception/ReflectionDocblockException.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpstan_phpdoc_parser::parser::ParserException;

/// `Exception\CannotCreateTag` (a `LogicException`).
pub const CANNOT_CREATE_TAG: &str = "phpDocumentor\\Reflection\\Exception\\CannotCreateTag";
/// `Exception\ParserException` (an `InvalidArgumentException`).
pub const PARSER_EXCEPTION: &str = "phpDocumentor\\Reflection\\Exception\\ParserException";
/// `Exception\PcreException` (an `InvalidArgumentException`).
pub const PCRE_EXCEPTION: &str = "phpDocumentor\\Reflection\\Exception\\PcreException";
/// `Webmozart\Assert\InvalidArgumentException`.
pub const ASSERT_EXCEPTION: &str = "Webmozart\\Assert\\InvalidArgumentException";
/// The class of phpstan/phpdoc-parser's `ParserException`.
pub const PHPSTAN_PARSER_EXCEPTION: &str = "PHPStan\\PhpDocParser\\Parser\\ParserException";

/// `new CannotCreateTag($message)`.
pub fn cannot_create_tag(message: &str) -> Thrown {
    Thrown::new(CANNOT_CREATE_TAG, message, 0)
}

/// `ParserException::from($exception)`.
#[must_use]
pub fn parser_exception_from(exception: &ParserException) -> Thrown {
    let mut thrown = Thrown::new(
        PARSER_EXCEPTION,
        format!("Failed to parse docblock: {}", exception.get_message()),
        0,
    );
    thrown.previous = Some(Box::new(Thrown::new(
        PHPSTAN_PARSER_EXCEPTION,
        exception.get_message(),
        0,
    )));
    thrown
}

/// The `preg_last_error()` codes `PcreException` knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PregError {
    /// `PREG_NO_ERROR`
    None,
    /// `PREG_INTERNAL_ERROR`
    Internal,
    /// `PREG_BACKTRACK_LIMIT_ERROR`
    BacktrackLimit,
    /// `PREG_RECURSION_LIMIT_ERROR`
    RecursionLimit,
    /// `PREG_BAD_UTF8_ERROR`
    BadUtf8,
    /// `PREG_BAD_UTF8_OFFSET_ERROR`
    BadUtf8Offset,
    /// `PREG_JIT_STACKLIMIT_ERROR`
    JitStackLimit,
}

/// `PcreException::createFromPhpError($errorCode)`.
#[must_use]
pub fn pcre_exception_from_php_error(error: PregError) -> Thrown {
    let message = match error {
        PregError::BacktrackLimit => "Backtrack limit error",
        PregError::RecursionLimit => "Recursion limit error",
        PregError::BadUtf8 => "Bad UTF8 error",
        PregError::BadUtf8Offset => "Bad UTF8 offset error",
        PregError::JitStackLimit => "Jit stacklimit error",
        PregError::None | PregError::Internal => "Unknown Pcre error",
    };
    Thrown::new(PCRE_EXCEPTION, message, 0)
}

/// `$exception instanceof InvalidArgumentException`.
#[must_use]
pub fn is_invalid_argument(thrown: &Thrown) -> bool {
    matches!(
        thrown.class.as_str(),
        "InvalidArgumentException" | ASSERT_EXCEPTION | PARSER_EXCEPTION | PCRE_EXCEPTION
    )
}

/// `$exception instanceof RuntimeException`.
#[must_use]
pub fn is_runtime_exception(thrown: &Thrown) -> bool {
    thrown.class == "RuntimeException"
}

/// `new InvalidArgumentException($message)`.
pub fn invalid_argument(message: impl Into<String>) -> Thrown {
    Thrown::new("InvalidArgumentException", message.into(), 0)
}
