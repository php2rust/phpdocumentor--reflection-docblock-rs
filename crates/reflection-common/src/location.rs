//! Port of phpDocumentor\Reflection\Location.php.
//!
//! Upstream: phpdocumentor/reflection-common src/Location.php

/// The location where an element occurs within a file.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Location {
    line_number: i64,
    column_number: i64,
}

impl Location {
    /// Initializes the location for an element using its line number in
    /// the file and optionally the column number (`0` for none).
    #[must_use]
    pub const fn new(line_number: i64, column_number: i64) -> Self {
        Self {
            line_number,
            column_number,
        }
    }

    /// Returns the line number that is covered by this location.
    #[must_use]
    pub const fn get_line_number(&self) -> i64 {
        self.line_number
    }

    /// Returns the column number (character position on a line) for this
    /// location object.
    #[must_use]
    pub const fn get_column_number(&self) -> i64 {
        self.column_number
    }
}
