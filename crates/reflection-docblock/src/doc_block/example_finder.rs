//! Port of `DocBlock\ExampleFinder`: the code an `@example` tag points
//! to.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/ExampleFinder.php

use std::path::{MAIN_SEPARATOR, Path};
use std::{env, fs};

use crate::doc_block::tags::Example;

/// `DocBlock\ExampleFinder`: the code an `@example` tag points to.
#[derive(Debug, Clone, Default)]
pub struct ExampleFinder {
    source_directory: String,
    example_directories: Vec<String>,
}

impl ExampleFinder {
    /// `find($example)`: the example's lines, or a "file not found" text.
    #[must_use]
    pub fn find(&self, example: &Example) -> String {
        let filename = example.get_file_path();
        let Some(lines) = self.get_example_file_contents(filename) else {
            return format!("** File not found : {filename} **");
        };
        let start = usize::try_from(example.get_starting_line() - 1).unwrap_or(0);
        let count = usize::try_from(example.get_line_count()).unwrap_or(0);
        // `array_slice($file, $offset, 0)` is empty.
        lines
            .iter()
            .skip(start)
            .take(count)
            .map(String::as_str)
            .collect()
    }

    /// `setSourceDirectory($directory)`.
    pub fn set_source_directory(&mut self, directory: &str) {
        directory.clone_into(&mut self.source_directory);
    }

    /// `getSourceDirectory()`.
    #[must_use]
    pub fn get_source_directory(&self) -> &str {
        &self.source_directory
    }

    /// `setExampleDirectories($directories)`.
    pub fn set_example_directories(&mut self, directories: Vec<String>) {
        self.example_directories = directories;
    }

    /// `getExampleDirectories()`.
    #[must_use]
    pub fn get_example_directories(&self) -> &[String] {
        &self.example_directories
    }

    fn get_example_file_contents(&self, filename: &str) -> Option<Vec<String>> {
        let mut normalized_path = self
            .example_directories
            .iter()
            .map(|directory| Self::construct_example_path(directory, filename))
            .find(|path| is_readable(path));
        if normalized_path.is_none() {
            let from_source = self.get_example_path_from_source(filename);
            let from_examples = Self::get_example_path_from_example_directory(filename);
            normalized_path = if is_readable(&from_source) {
                Some(from_source)
            } else if is_readable(&from_examples) {
                Some(from_examples)
            } else if is_readable(filename) {
                Some(filename.to_owned())
            } else {
                None
            };
        }
        let contents = fs::read(normalized_path?).ok()?;
        Some(file_lines(&String::from_utf8_lossy(&contents)))
    }

    fn get_example_path_from_example_directory(file: &str) -> String {
        let cwd = env::current_dir()
            .map_or_else(|_| String::new(), |dir| dir.to_string_lossy().into_owned());
        format!("{cwd}{MAIN_SEPARATOR}examples{MAIN_SEPARATOR}{file}")
    }

    fn construct_example_path(directory: &str, file: &str) -> String {
        format!(
            "{}{MAIN_SEPARATOR}{file}",
            directory.trim_end_matches(['\\', '/'])
        )
    }

    fn get_example_path_from_source(&self, file: &str) -> String {
        format!(
            "{}{MAIN_SEPARATOR}{}",
            self.source_directory.trim_matches(['\\', '/']),
            file.trim_matches('"')
        )
    }
}

/// `is_readable($path)`.
fn is_readable(path: &str) -> bool {
    fs::File::open(Path::new(path)).is_ok()
}

/// `file($path)`: the lines with their line endings.
fn file_lines(contents: &str) -> Vec<String> {
    contents.split_inclusive('\n').map(str::to_owned).collect()
}
