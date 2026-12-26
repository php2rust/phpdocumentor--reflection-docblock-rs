//! Upstream: phpdocumentor/reflection-docblock tests/integration/InterpretingDocBlocksTest.php
//!
//! The tests that include docs/examples/*.php run the example's code here.

use php2rs_phpdocumentor_reflection_docblock::DocBlock;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tag::Tag;
use php2rs_phpdocumentor_reflection_docblock::doc_block::tags::{
    Generic, InvalidTag, Method, MethodParameter, Param, Return_, See, Since, Template,
};
use php2rs_phpdocumentor_type_resolver::{Context, Type};

use crate::common::{boxed, description, doc_block_factory, downcast, object};

#[test]
fn testInterpretingSummaryWithEllipsis() {
    let docblock = "/**
 * This is a short (...) description.
 *
 * This is a long description.
 *
 * @return void
 */";
    let phpdoc = doc_block_factory().create(docblock, None, None).unwrap();
    assert_eq!("This is a short (...) description.", phpdoc.get_summary());
    assert_eq!(
        "This is a long description.",
        phpdoc.get_description().render(None).unwrap()
    );
    assert_eq!(1, phpdoc.get_tags().len());
    assert!(phpdoc.has_tag("return"));
}

/// docs/examples/01-interpreting-a-simple-docblock.php
#[test]
fn testInterpretingASimpleDocBlock() {
    let doc_comment = "/**
 * This is an example of a summary.
 *
 * This is a Description. A Summary and Description are separated by either
 * two subsequent newlines (thus a whiteline in between as can be seen in this
 * example), or when the Summary ends with a dot (`.`) and some form of
 * whitespace.
 */";
    let docblock = doc_block_factory().create(doc_comment, None, None).unwrap();
    let description_text =
        "This is a Description. A Summary and Description are separated by either
two subsequent newlines (thus a whiteline in between as can be seen in this
example), or when the Summary ends with a dot (`.`) and some form of
whitespace.";
    assert_eq!("This is an example of a summary.", docblock.get_summary());
    assert_eq!(
        description_text,
        docblock.get_description().render(None).unwrap()
    );
    assert_eq!(docblock.get_tags(), []);
}

/// docs/examples/02-interpreting-tags.php
#[test]
fn testInterpretingTags() {
    let doc_comment = "/**
 * This is an example of a summary.
 *
 * @see \\phpDocumentor\\Reflection\\DocBlock\\StandardTagFactory
 */";
    let docblock = doc_block_factory().create(doc_comment, None, None).unwrap();
    let has_see_tag = docblock.has_tag("see");
    let tags = docblock.get_tags();
    let see_tags = docblock.get_tags_by_name("see");

    assert!(has_see_tag);
    assert_eq!(1, tags.len());
    assert_eq!(1, see_tags.len());
    downcast::<See>(tags[0].as_ref());
    let see_tag = downcast::<See>(see_tags[0]);
    assert_eq!(
        "\\phpDocumentor\\Reflection\\DocBlock\\StandardTagFactory",
        see_tag.get_reference().to_string()
    );
    // `(string) null` is ''.
    assert_eq!(
        "",
        see_tag
            .get_description()
            .map_or_else(String::new, ToString::to_string)
    );
}

/// docs/examples/playing-with-descriptions/02-escaping.php
#[test]
fn testDescriptionsCanEscapeAtSignsAndClosingBraces() {
    let doc_comment = "/**
 * This is an example of a summary.
 *
 * You can escape the @-sign by surrounding it with braces, for example: {@}. And escape a closing brace within an
 * inline tag by adding an opening brace in front of it like this: {}.
 *
 * Here are example texts where you can see how they could be used in a real life situation:
 *
 *     This is a text with an {@internal inline tag where a closing brace ({}) is shown}.
 *     Or an {@internal inline tag with a literal {{@}link{} in it}.
 *
 * Do note that an {@internal inline tag that has an opening brace ({) does not break out}.
 */";
    let docblock = doc_block_factory().create(doc_comment, None, None).unwrap();
    let found_description = docblock.get_description().render(None).unwrap();
    assert_eq!(
        "You can escape the @-sign by surrounding it with braces, for example: @. And escape a closing brace within an
inline tag by adding an opening brace in front of it like this: }.

Here are example texts where you can see how they could be used in a real life situation:

    This is a text with an {@internal inline tag where a closing brace (}) is shown}.
    Or an {@internal inline tag with a literal {@link} in it}.

Do note that an {@internal inline tag that has an opening brace ({) does not break out}.",
        found_description
    );
}

#[test]
fn testMultilineTags() {
    let doc_comment = "/**
 * This is an example of a summary.
 *
 * @param array<
 *   int,
 *   string     
 * > $store
 */";
    let docblock = doc_block_factory().create(doc_comment, None, None).unwrap();
    assert_eq!(
        vec![boxed(Param::new(
            Some("store"),
            Some(Type::array(Some(Type::String), Some(Type::Integer))),
            false,
            Some(description("")),
            false,
        ))],
        docblock.get_tags()
    );
}

#[test]
fn testMethodRegression() {
    let doc_comment = "/**
 * This is an example of a summary.
 *
 * @method void setInteger(integer $integer)
 */";
    let docblock = doc_block_factory().create(doc_comment, None, None).unwrap();
    assert_eq!(
        vec![boxed(
            Method::new(
                "setInteger",
                vec![MethodParameter::new(
                    "integer",
                    Type::Integer,
                    false,
                    false,
                    None
                )],
                Some(Type::Void),
                false,
                Some(description("")),
                false,
            )
            .unwrap()
        )],
        docblock.get_tags()
    );
}

#[test]
fn testInvalidTypeParamResultsInInvalidTag() {
    let doc_comment = "
/**
 * This is an example of a summary.
 *
 * @param array\\Foo> $test
 */
";
    let docblock = doc_block_factory().create(doc_comment, None, None).unwrap();
    let tags = docblock.get_tags();
    assert_eq!(1, tags.len());
    let tag = downcast::<InvalidTag>(tags[0].as_ref());
    assert_eq!(
        "Failed to parse docblock: Unexpected token \">\", expected variable at offset 16 on line 1",
        tag.get_exception().unwrap().message.to_string_lossy()
    );
}

#[test]
fn testConstantReferenceTypes() {
    let doc_comment = "    /**
     * @return self::STATUS_*
     */";
    let docblock = doc_block_factory().create(doc_comment, None, None).unwrap();
    assert_eq!(
        vec![boxed(Return_::new(
            Type::ConstExpression {
                owner: Box::new(Type::SelfType(Vec::new())),
                expression: "STATUS_*".to_owned(),
            },
            Some(description("")),
        ))],
        docblock.get_tags()
    );
}

#[test]
fn testRegressionWordpressDocblocks() {
    let doc_comment = "    /**
     * Install a package.
     *
     * Copies the contents of a package from a source directory, and installs them in
     * a destination directory. Optionally removes the source. It can also optionally
     * clear out the destination folder if it already exists.
     *
     * @since 2.8.0
     * @since 6.2.0 Use move_dir() instead of copy_dir() when possible.
     *
     * @global WP_Filesystem_Base $wp_filesystem        WordPress filesystem subclass.
     * @global array              $wp_theme_directories
     *
     * @param array|string $args {
     *     Optional. Array or string of arguments for installing a package. Default empty array.
     *
     *     @type string $source                      Required path to the package source. Default empty.
     *     @type string $destination                 Required path to a folder to install the package in.
     *                                               Default empty.
     *     @type bool   $clear_destination           Whether to delete any files already in the destination
     *                                               folder. Default false.
     *     @type bool   $clear_working               Whether to delete the files from the working directory
     *                                               after copying them to the destination. Default false.
     *     @type bool   $abort_if_destination_exists Whether to abort the installation if
     *                                               the destination folder already exists. Default true.
     *     @type array  $hook_extra                  Extra arguments to pass to the filter hooks called by
     *                                               WP_Upgrader::install_package(). Default empty array.
     * }
     *
     * @return array|WP_Error The result (also stored in `WP_Upgrader::$result`), or a WP_Error on failure.
     */";
    let docblock = doc_block_factory().create(doc_comment, None, None).unwrap();
    let expected = DocBlock::new(
        "Install a package.",
        Some(description(
            "Copies the contents of a package from a source directory, and installs them in\n\
             a destination directory. Optionally removes the source. It can also optionally\n\
             clear out the destination folder if it already exists.",
        )),
        vec![
            boxed(Since::new(Some("2.8.0"), Some(description(""))).unwrap()),
            boxed(
                Since::new(
                    Some("6.2.0"),
                    Some(description(
                        "Use move_dir() instead of copy_dir() when possible.",
                    )),
                )
                .unwrap(),
            ),
            boxed(
                Generic::new(
                    "global",
                    Some(description(
                        "WP_Filesystem_Base $wp_filesystem        WordPress filesystem subclass.",
                    )),
                )
                .unwrap(),
            ),
            boxed(
                Generic::new(
                    "global",
                    Some(description("array              $wp_theme_directories")),
                )
                .unwrap(),
            ),
            boxed(Param::new(
                Some("args"),
                Some(Type::compound(vec![Type::array(None, None), Type::String])),
                false,
                Some(description(
                    "{
    Optional. Array or string of arguments for installing a package. Default empty array.

    @type string $source                      Required path to the package source. Default empty.
    @type string $destination                 Required path to a folder to install the package in.
                                              Default empty.
    @type bool   $clear_destination           Whether to delete any files already in the destination
                                              folder. Default false.
    @type bool   $clear_working               Whether to delete the files from the working directory
                                              after copying them to the destination. Default false.
    @type bool   $abort_if_destination_exists Whether to abort the installation if
                                              the destination folder already exists. Default true.
    @type array  $hook_extra                  Extra arguments to pass to the filter hooks called by
                                              WP_Upgrader::install_package(). Default empty array.
}",
                )),
                false,
            )),
            boxed(Return_::new(
                Type::compound(vec![Type::array(None, None), object("\\WP_Error")]),
                Some(description(
                    "The result (also stored in `WP_Upgrader::$result`), or a WP_Error on failure.",
                )),
            )),
        ],
        Some(Context::new("\\", Vec::new())),
        None,
        false,
        false,
    );
    assert_eq!(expected, docblock);
}

#[test]
fn testIndentationIsKept() {
    let doc_comment = "\t/**
\t * Registers the script module if no script module with that script module
\t * identifier has already been registered.
\t *
\t * @since 6.5.0
\t *
\t * @param array             $deps     {
\t *                                        Optional. List of dependencies.
\t *
\t *                                        @type string|array ...$0 {
\t *                                            An array of script module identifiers of the dependencies of this script
\t *                                            module. The dependencies can be strings or arrays. If they are arrays,
\t *                                            they need an `id` key with the script module identifier, and can contain
\t *                                            an `import` key with either `static` or `dynamic`. By default,
\t *                                            dependencies that don't contain an `import` key are considered static.
\t *
\t *                                            @type string $id     The script module identifier.
\t *                                            @type string $import Optional. Import type. May be either `static` or
\t *                                                                 `dynamic`. Defaults to `static`.
\t *                                        }
\t *                                    }
\t */";
    let docblock = doc_block_factory().create(doc_comment, None, None).unwrap();
    let expected = DocBlock::new(
        "Registers the script module if no script module with that script module
identifier has already been registered.",
        Some(description("")),
        vec![
            boxed(Since::new(Some("6.5.0"), Some(description(""))).unwrap()),
            boxed(Param::new(
                Some("deps"),
                Some(Type::array(None, None)),
                false,
                Some(description(
                    "{
    Optional. List of dependencies.

    @type string|array ...$0 {
        An array of script module identifiers of the dependencies of this script
        module. The dependencies can be strings or arrays. If they are arrays,
        they need an `id` key with the script module identifier, and can contain
        an `import` key with either `static` or `dynamic`. By default,
        dependencies that don't contain an `import` key are considered static.

        @type string $id     The script module identifier.
        @type string $import Optional. Import type. May be either `static` or
                             `dynamic`. Defaults to `static`.
    }
}",
                )),
                false,
            )),
        ],
        Some(Context::new("\\", Vec::new())),
        None,
        false,
        false,
    );
    assert_eq!(expected, docblock);
}

#[test]
fn testProcessTemplateTag() {
    let doc_comment = "        /** 
         * @template T as \\Type this is a description
         * @template TDefault as \\Type = \\String_ this is a description
         */";
    let docblock = doc_block_factory().create(doc_comment, None, None).unwrap();
    assert_eq!(
        vec![
            boxed(Template::new(
                "T",
                Some(object("\\Type")),
                Some(Type::Mixed),
                Some(description("this is a description")),
            )),
            boxed(Template::new(
                "TDefault",
                Some(object("\\Type")),
                Some(object("\\String_")),
                Some(description("this is a description")),
            )),
        ],
        docblock.get_tags()
    );
}

#[test]
fn testParamTagDescriptionIsCorrectly() {
    let doc_comment = "
\t/**
\t * @param int $baz Lorem ipsum dolor sit amet, consectetur adipiscing elit. Maecenas varius, tellus in cursus
\t *     dictum, justo odio sagittis velit, id iaculis mi dui id nisi.
\t */
";
    let docblock = doc_block_factory().create(doc_comment, None, None).unwrap();
    let param_tags = docblock.get_tags_with_type_by_name("param")[0];
    assert_eq!(
        "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Maecenas varius, tellus in cursus
dictum, justo odio sagittis velit, id iaculis mi dui id nisi.",
        param_tags.get_description().unwrap().to_string()
    );
}

#[test]
fn testParamBlockDescriptionPreservesStarContinuationLines() {
    let doc_comment = "/**
 * @param array $foo {
 *     Description of foo.
 *
 *     @type string $bar Description of bar with
 *                       * a list
 *                       * spanning *multiple* lines
 * }
 */";
    let docblock = doc_block_factory().create(doc_comment, None, None).unwrap();
    assert_eq!(
        vec![boxed(Param::new(
            Some("foo"),
            Some(Type::array(None, None)),
            false,
            Some(description(
                "{
    Description of foo.

    @type string $bar Description of bar with
                      * a list
                      * spanning *multiple* lines
}",
            )),
            false,
        ))],
        docblock.get_tags()
    );
}
