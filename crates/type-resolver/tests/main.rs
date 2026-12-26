//! The integration tests, built as one binary.
//!
//! Upstream: none

#![allow(non_snake_case, reason = "the test names are PHPUnit's")]

mod collection_resolver_test;
mod common;
mod context_factory_recorded_test;
mod differences_test;
mod fqsen_resolver_test;
mod integer_range_resolver_test;
mod numeric_resolver_test;
mod pseudo_types;
mod type_resolver_test;
mod types;
