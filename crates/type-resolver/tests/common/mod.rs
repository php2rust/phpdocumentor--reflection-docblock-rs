//! Helpers for the tests.
//!
//! Upstream: none

#![expect(
    clippy::unwrap_used,
    reason = "test helpers may panic, as test functions may"
)]

use reflection_common::Fqsen;
use type_resolver::Type;

/// `new Fqsen($fqsen)`.
pub fn fqsen(fqsen: &str) -> Fqsen {
    Fqsen::new(fqsen).unwrap()
}

/// `new Object_(new Fqsen($fqsen))`.
pub fn object(fqsen: &str) -> Type {
    Type::object(Some(self::fqsen(fqsen))).unwrap()
}
