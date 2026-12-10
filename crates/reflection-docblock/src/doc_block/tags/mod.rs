//! Port of the `DocBlock\Tags` namespace: one type per tag class.
//!
//! Upstream: none

pub mod author;
pub mod covers;
pub mod deprecated;
pub mod example;
pub mod factory;
pub mod formatter;
pub mod generic;
pub mod invalid_tag;
pub mod link;
pub mod method;
pub mod method_parameter;
pub mod param;
pub mod property;
pub mod reference;
pub mod see;
pub mod since;
pub mod source;
pub mod template;
pub mod typed;
pub mod uses;
pub mod var;
pub mod version;

pub use author::Author;
pub use covers::Covers;
pub use deprecated::Deprecated;
pub use example::Example;
pub use generic::Generic;
pub use invalid_tag::InvalidTag;
pub use link::Link;
pub use method::Method;
pub use method_parameter::MethodParameter;
pub use param::Param;
pub use property::{Property, PropertyRead, PropertyWrite};
pub use see::See;
pub use since::Since;
pub use source::Source;
pub use template::Template;
pub use typed::{
    Extends_, Implements_, Mixin, Return_, TemplateCovariant, TemplateExtends, TemplateImplements,
    Throws,
};
pub use uses::Uses;
pub use var::Var_;
pub use version::Version;
