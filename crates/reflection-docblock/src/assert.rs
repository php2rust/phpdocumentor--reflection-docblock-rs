//! The checks of webmozart/assert (2.6.0) that this library makes and
//! that Rust types do not already make. Each failure is a
//! `Webmozart\Assert\InvalidArgumentException` with webmozart's message.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::Thrown;

use crate::exception::ASSERT_EXCEPTION;

fn fail(message: String) -> Thrown {
    Thrown::new(ASSERT_EXCEPTION, message, 0)
}

/// `Assert::stringNotEmpty($value)` for a string.
pub fn string_not_empty(value: &str) -> Result<(), Thrown> {
    if value.is_empty() {
        return Err(fail("Expected a value not identical to \"\".".to_owned()));
    }
    Ok(())
}

/// `Assert::notEmpty($value)` for a string: `''` and `'0'` are empty.
pub fn not_empty(value: &str) -> Result<(), Thrown> {
    if value.is_empty() || value == "0" {
        return Err(fail(format!(
            "Expected a non-empty value. Got: \"{value}\""
        )));
    }
    Ok(())
}

/// `Assert::greaterThanEq($value, $limit)` for integers.
pub fn greater_than_eq(value: i64, limit: i64) -> Result<(), Thrown> {
    if value < limit {
        return Err(fail(format!(
            "Expected a value greater than or equal to {limit}. Got: {value}"
        )));
    }
    Ok(())
}

/// `Assert::notNull($value)`.
pub fn not_null<T>(value: Option<T>) -> Result<T, Thrown> {
    value.ok_or_else(|| fail("Expected a value other than null.".to_owned()))
}
