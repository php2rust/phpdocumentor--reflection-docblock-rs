//! Upstream: phpdocumentor/reflection-docblock tests/unit/Exception/PcreExceptionTest.php

use php2rs_phpdocumentor_reflection_docblock::exception::{
    PregError, pcre_exception_from_php_error,
};
use rstest::rstest;

#[rstest]
#[case::backtrack_limit(PregError::BacktrackLimit, "Backtrack limit error")]
#[case::recursion_limit(PregError::RecursionLimit, "Recursion limit error")]
#[case::bad_utf8(PregError::BadUtf8, "Bad UTF8 error")]
#[case::bad_utf8_offset(PregError::BadUtf8Offset, "Bad UTF8 offset error")]
#[case::jit_stacklimit(PregError::JitStackLimit, "Jit stacklimit error")]
#[case::no_error(PregError::None, "Unknown Pcre error")]
#[case::internal(PregError::Internal, "Unknown Pcre error")]
fn testErrorConversion(#[case] error_code: PregError, #[case] message: &str) {
    assert_eq!(
        message,
        pcre_exception_from_php_error(error_code)
            .message
            .to_string_lossy()
    );
}
