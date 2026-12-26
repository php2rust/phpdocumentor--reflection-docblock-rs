//! The integration tests, built as one binary.
//!
//! Upstream: none

#![allow(non_snake_case, reason = "the test names are PHPUnit's")]

mod common;
mod differences_test;
mod integration;
mod recorded_test;
mod unit;
