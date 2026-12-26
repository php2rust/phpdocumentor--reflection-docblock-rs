//! Upstream: phpdocumentor/reflection-docblock tests/unit/DocBlock/Tags/Factory/AbstractPHPStanFactoryTest.php
//!
//! PHP mocks the `PHPStanFactory`; here a test double answers `supports()`
//! and `create()` as the mock does.

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_reflection_docblock::doc_block::description_factory::DescriptionFactory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::factory::{
    AbstractPHPStanFactory, PHPStanFactory,
};
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::{Generic, InvalidTag};
use php2rs_phpdocumentor_reflection_docblock::exception::PHPSTAN_PARSER_EXCEPTION;
use php2rs_phpdocumentor_type_resolver::Context;
use php2rs_phpstan_phpdoc_parser::ast::php_doc::PhpDocTagNode;

use crate::common::{downcast, tag_factory};

/// A `PHPStanFactory` mock.
struct FactoryDouble {
    supports: bool,
    create: fn() -> Result<Box<dyn Tag>, Thrown>,
}

impl PHPStanFactory for FactoryDouble {
    fn create(
        &self,
        _node: &PhpDocTagNode,
        _context: &Context,
        _descriptions: &DescriptionFactory<'_>,
    ) -> Result<Box<dyn Tag>, Thrown> {
        (self.create)()
    }

    fn supports(&self, _node: &PhpDocTagNode, _context: &Context) -> bool {
        self.supports
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "a test helper; it panics as a test does"
)]
fn create(factory: FactoryDouble, tag_line: &str) -> Box<dyn Tag> {
    let tags = tag_factory();
    let descriptions = DescriptionFactory::new(&tags);
    let sut = AbstractPHPStanFactory::new(vec![Box::new(factory)]);
    sut.create(tag_line, None, &descriptions).unwrap()
}

/// The tag the mocked factory returns.
fn tag() -> Result<Box<dyn Tag>, Thrown> {
    Ok(Box::new(Generic::new("mocked", None)?))
}

#[test]
fn testCreateReturnsTagFromSupportingFactory() {
    let result = create(
        FactoryDouble {
            supports: true,
            create: tag,
        },
        "@param string $param",
    );
    assert_eq!(vec![tag().unwrap()], vec![result]);
}

#[test]
fn testCreateReturnsInvalidTagWhenNoFactorySupports() {
    let result = create(
        FactoryDouble {
            supports: false,
            create: tag,
        },
        "@unknown string $param",
    );
    let result = downcast::<InvalidTag>(result.as_ref());
    assert_eq!("@unknown", result.get_name());
}

#[test]
fn testCreateReturnsInvalidTagWithErrorOnFactoryRuntimeException() {
    let result = create(
        FactoryDouble {
            supports: true,
            create: || Err(Thrown::new("RuntimeException", "Factory error", 0)),
        },
        "@param string $param",
    );
    let result = downcast::<InvalidTag>(result.as_ref());
    assert_eq!(
        "Factory error",
        result.get_exception().unwrap().message.to_string_lossy()
    );
}

#[test]
fn testCreateReturnsInvalidTagWithErrorOnFactoryParserException() {
    let exception = Thrown::new(PHPSTAN_PARSER_EXCEPTION, "Parser error", 0);
    let result = create(
        FactoryDouble {
            supports: true,
            create: || Err(Thrown::new(PHPSTAN_PARSER_EXCEPTION, "Parser error", 0)),
        },
        "@param string $param",
    );
    let result = downcast::<InvalidTag>(result.as_ref());
    assert_eq!(Some(&exception), result.get_exception());
}
