//! Port of `Tags\Var_`.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Var_.php

use crate::doc_block::tags::property::variable_tag;

variable_tag!(
    /// `Tags\Var_`: `@var Type $name description`.
    Var_,
    "var"
);
