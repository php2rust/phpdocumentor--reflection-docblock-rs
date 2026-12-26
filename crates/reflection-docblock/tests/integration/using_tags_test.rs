//! Upstream: phpdocumentor/reflection-docblock tests/integration/UsingTagsTest.php
//!
//! docs/examples/04-adding-your-own-tag.php declares `MyTag`; here it is a
//! Rust tag type, registered with its `create()`.

use std::any::Any;
use std::fmt;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_reflection_docblock::doc_block::description::Description;
use php2rs_phpdocumentor_reflection_docblock::doc_block::description_factory::DescriptionFactory;
use php2rs_phpdocumentor_reflection_docblock::doc_block::serializer::Serializer;
use php2rs_phpdocumentor_reflection_docblock::doc_block::standard_tag_factory::TagHandler;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::{DocBlockFactory, assert};
use php2rs_phpdocumentor_type_resolver::Context;

use crate::common::downcast;

#[derive(Debug, Clone, PartialEq)]
struct MyTag {
    description: Option<Description>,
}

impl MyTag {
    fn create(
        body: &str,
        description_factory: Option<&DescriptionFactory<'_>>,
        context: Option<&Context>,
    ) -> Result<Self, Thrown> {
        let description_factory = assert::not_null(description_factory)?;
        Ok(Self {
            description: Some(description_factory.create(body, context)?),
        })
    }
}

impl fmt::Display for MyTag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.description
            .as_ref()
            .map_or(Ok(()), |description| description.fmt(f))
    }
}

impl Tag for MyTag {
    fn get_name(&self) -> &'static str {
        "my-tag"
    }

    fn get_description(&self) -> Option<&Description> {
        self.description.as_ref()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn clone_box(&self) -> Box<dyn Tag> {
        Box::new(self.clone())
    }

    fn eq_tag(&self, other: &dyn Tag) -> bool {
        other.downcast_ref::<Self>() == Some(self)
    }
}

#[test]
fn testAddingYourOwnTagUsingAStaticMethodAsFactory() {
    let doc_comment = "/**
 * This is an example of a summary.
 *
 * @my-tag I have a description
 */";
    let custom_tags = vec![(
        "my-tag".to_owned(),
        TagHandler::class(|a| {
            Ok(Some(Box::new(MyTag::create(
                a.body,
                Some(a.descriptions),
                Some(a.context),
            )?) as Box<dyn Tag>))
        }),
    )];
    let factory = DocBlockFactory::create_instance(custom_tags).unwrap();
    let docblock = factory.create(doc_comment, None, None).unwrap();
    let custom_tag_objects = docblock.get_tags_by_name("my-tag");
    let serializer = Serializer::new(0, "", true, None, None, "\n");
    let reconstituted_doc_comment = serializer.get_doc_comment(&docblock);

    let my_tag = downcast::<MyTag>(custom_tag_objects[0]);
    assert_eq!("my-tag", my_tag.get_name());
    assert_eq!(
        "I have a description",
        my_tag.get_description().unwrap().to_string()
    );
    assert_eq!(doc_comment, reconstituted_doc_comment);
}
