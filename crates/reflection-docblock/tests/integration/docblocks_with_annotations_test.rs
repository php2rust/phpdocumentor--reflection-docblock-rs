//! Upstream: phpdocumentor/reflection-docblock tests/integration/DocblocksWithAnnotationsTest.php

use crate::common::doc_block_factory;

#[test]
fn testDocblockWithAnnotations() {
    let doc_comment = r#"            /**
     * @var \DateTime[]
     * @Groups({"a", "b"})
     * @ORM\Entity
     */"#;
    let docblock = doc_block_factory().create(doc_comment, None, None).unwrap();
    assert_eq!(3, docblock.get_tags().len());
}

#[test]
fn testDocblockWithAnnotationHavingZeroValue() {
    let doc_comment = "            /**
     * @my-tag 0
     */";
    let docblock = doc_block_factory().create(doc_comment, None, None).unwrap();
    // `(int) '@my-tag 0'` is 0: the rendition starts with `@`.
    let rendered = docblock.get_tags_by_name("my-tag")[0].render(None);
    assert_eq!("@my-tag 0", rendered);
}
