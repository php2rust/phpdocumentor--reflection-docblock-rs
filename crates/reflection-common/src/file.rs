//! Port of phpDocumentor\Reflection\File.php.
//!
//! Upstream: phpdocumentor/reflection-common src/File.php

/// Interface for files processed by the `ProjectFactory`.
pub trait File {
    /// Returns the content of the file as a string.
    fn get_contents(&self) -> String;

    /// Returns md5 hash of the file.
    fn md5(&self) -> String;

    /// Returns an relative path to the file.
    fn path(&self) -> String;
}
