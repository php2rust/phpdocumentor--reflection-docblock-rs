//! Upstream: phpdocumentor/reflection-docblock tests/integration/ReconstitutingADocBlockTest.php

use php2rs_phpdocumentor_reflection_docblock::doc_block::serializer::Serializer;
use php2rs_phpdocumentor_type_resolver::Context;

use crate::common::doc_block_factory;

/// docs/examples/03-reconstituting-a-docblock.php
#[test]
fn testReconstituteADocBlock() {
    let doc_comment = "/**
 * This is an example of a summary.
 *
 * And here is an example of the description
 * of a DocBlock that can span multiple lines.
 *
 * @see \\phpDocumentor\\Reflection\\DocBlock\\StandardTagFactory
 */";
    let docblock = doc_block_factory().create(doc_comment, None, None).unwrap();
    let serializer = Serializer::new(0, "", true, None, None, "\n");
    let reconstituted_doc_comment = serializer.get_doc_comment(&docblock);
    assert_eq!(doc_comment, reconstituted_doc_comment);
}

/// PHP reads the doc comment of the test method by reflection and the
/// context of its class with `ContextFactory`; here the comment is given
/// and the context has the test file's namespace.
#[test]
fn testDescriptionCanContainPercent() {
    let doc_comment = "/**
     * Method
     *
     * Method which contains a modulo sign (%) in its description.
     *
     * @uses \\phpDocumentor\\Reflection\\DocBlock\\Tags\\Generic
     * @uses \\phpDocumentor\\Reflection\\DocBlock\\Tags\\BaseTag
     * @uses \\phpDocumentor\\Reflection\\DocBlock\\Tags\\Formatter\\PassthroughFormatter
     *
     * @covers ::__construct
     * @covers ::render
     * @covers ::__toString
     */";
    let context = Context::new("phpDocumentor\\Reflection", Vec::new());
    let docblock = doc_block_factory()
        .create(doc_comment, Some(&context), None)
        .unwrap();
    let fixture = docblock.get_description();
    let expected = "Method which contains a modulo sign (%) in its description.";
    assert_eq!(expected, fixture.to_string());
}
