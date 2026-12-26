# Differences from PHP

This is the complete list of the known differences between
`php2rs-phpdocumentor-reflection-common` and `phpdocumentor/reflection-common` 2.2.1,
`php2rs-phpdocumentor-type-resolver` and `phpdocumentor/type-resolver` 2.1.0, and
`php2rs-phpdocumentor-reflection-docblock` and `phpdocumentor/reflection-docblock` 6.0.3.
Each one has its reason, and the test that fixes the behaviour of the port. "Types" in the
last column means that the compiler enforces it.

Review: tests and source compared with the PHP source on 2026-12-26
(`parity/ported-test-audit.tsv`). The recorded data in `crates/*/tests/data` gives the same
results as PHP 8.4. In the review, more than 50,000 more generated types and doc comments and
about 30,000 PHP source files were compared with PHP; they are not in the repository. They gave no
difference that is not in this list.
Approved by the owner on 2026-12-26.

## All three packages

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | Methods throw exceptions. | They return `Err` with a `Thrown`: the PHP class name and the same message. | Rust has no exceptions. | `fqsen_test.rs`, `type_resolver_test.rs`, `doc_block_factory_test.rs` |

## phpdocumentor/type-resolver

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 2 | Each type is a class. A program can write its own classes of `Type`. | `Type` is an enum with one variant for each class of the package. `instance_of()` takes the short PHP class name. | Rust has no open class hierarchy. | Types |
| 3 | `TypeResolver::addKeyword()` takes a class name. It throws an exception when the class does not exist or is not a `Type`. | `add_keyword()` takes a function that makes the `Type`. | Rust cannot make an object from a class name. | `type_resolver_test.rs::testAddingAKeyword` |
| 4 | `ContextFactory::createFromReflector()` takes an object of PHP's Reflection extension. It throws an `UnexpectedValueException` for an unknown kind. | It takes the enum `Reflector`, which has the namespace name and the file name of the class. | Rust has no reflection. | `types/context_factory_test.rs` |
| 5 | `ContextFactory` reads the source with `token_get_all()`, which continues after an error. | It reads the source with the lexer of `mago-syntax`. At a character or a string that this lexer refuses, the search for `use` statements ends. | PHP's tokenizer is part of PHP. | `differences_test.rs::the_context_ends_at_a_lexer_error` |
| 6 | PHP reads types that are nested as deeply as `memory_limit` permits. | The resolver and `to_string()` do the same. But Rust frees, clones and compares a nested type with recursion on the stack of the thread, so a type of some thousand levels can stop the process there. | Rust's generated code for these operations is recursive. | `type_resolver_test.rs::a_type_can_be_nested_deeply` (1,000 levels) |

## phpdocumentor/reflection-docblock

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 7 | `registerTagHandler()` takes a class name or a factory object. PHP finds the arguments of `create()` by reflection. It throws an exception for a wrong class name. | It takes a `TagHandler`: a function or a `HandlerFactory`. The function reads its arguments from `CreateArguments`. | Rust has no reflection. | `standard_tag_factory_test.rs::testRegisteringAHandlerForANewTag` |
| 8 | `addService()` uses the class name of the service when there is no alias. | `add_service()` needs an alias. | A value has no class name at run time. | `standard_tag_factory_test.rs::testAddServiceToServiceLocator` |
| 9 | A program can replace the services `DescriptionFactory`, `TypeResolver` and `FqsenResolver` with `addService()`. | The tag factory always gives its own to the tag handlers. A replacement is only available with `CreateArguments::service()`. | The description factory borrows the tag factory. | None |
| 10 | `TemplateExtends` is a subclass of `Extends_`, and `TemplateImplements` of `Implements_`. | They are separate structs. | Rust has no inheritance. | Types |
| 11 | `InvalidTag::withError()` removes closures and resources from the backtrace of the exception. | A `Thrown` has no backtrace. | Rust errors do not keep PHP's call arguments. | Types |
| 12 | `AlignFormatter` throws a `ValueError` (from `str_repeat()`) for a tag whose name is more than one character longer than the longest name it was given. | It gives no space between the name and the text. | `format()` returns a string, not a `Result`. | `differences_test.rs::a_tag_longer_than_the_aligned_tags_gets_no_padding` |
| 13 | A program can give a `Description` a template with each conversion of `vsprintf()`. | The template can have `%%`, `%s` and `%1$s`. The package makes no others. Another conversion gives an `Unsupported` error. | The port has a small `vsprintf()`. | `differences_test.rs::a_template_has_only_string_conversions` |
| 14 | `Description::__toString()` throws a `ValueError` for a template that names a missing tag. | `Description::render()` gives this error. `Display` gives a formatting error, and `to_string()` panics. | The trait `Display` cannot give another error. | `differences_test.rs::a_template_has_only_string_conversions` |
| 15 | The search for inline tags throws a `PcreException` when it is too large for `pcre.backtrack_limit` or for the stack of PCRE. | There is no limit. The result is the same as that of PHP with a larger limit. | The port does not use PCRE for this pattern. | `differences_test.rs::inline_tags_have_no_limit` |
