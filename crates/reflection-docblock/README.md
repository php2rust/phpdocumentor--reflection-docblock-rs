# phpdocumentor-reflection-docblock

A Rust port of [phpdocumentor/reflection-docblock](https://github.com/phpDocumentor/ReflectionDocBlock)
6.0.3 (`parity/packages.tsv`). Library name: `reflection_docblock`.
Typed tags are parsed with php2rust's port of phpstan/phpdoc-parser, and
their types are resolved with `type_resolver`, as upstream does.

## Contract

| Upstream | Rust | Evidence |
| --- | --- | --- |
| `DocBlockFactory` | `DocBlockFactory<T: TagFactory>` | DocBlockFactoryTest (13 cases), the integration tests (25). `create()` takes a string; `create_from()` takes a `DocCommentSource` (an object with `getDocComment()`). |
| `DocBlock` | `DocBlock` | DocBlockTest (13). `removeTag()` takes the tag's address (`*const dyn Tag`), taken from `get_tags()`. |
| `DocBlock\Tag`, `Tags\BaseTag`, `Tags\TagWithType` | `Tag`, `TagWithType` traits | `__toString()` is `Display`; `instanceof` is `downcast_ref::<T>()`. |
| `DocBlock\Tags\*` | one struct per tag class (`Tags\Return_` is `Return_`, ...) | The tag tests (one file each). |
| `StandardTagFactory`, `TagFactory` | `StandardTagFactory`, `TagFactory` trait | StandardTagFactoryTest (40 cases). |
| `Tags\Factory\*` | `PHPStanFactory` trait, one struct per factory | The factory tests. |
| `DescriptionFactory`, `Description` | `DescriptionFactory`, `Description` | DescriptionFactoryTest, DescriptionTest. |
| `Serializer`, `ExampleFinder` | `Serializer`, `ExampleFinder` | SerializerTest (5), ExampleFinderTest (1). |
| `Exception\*` | `Thrown` with the PHP class name (`exception` module) | PcreExceptionTest (7 cases). |
| `Utils::pregSplit()` | `utils::preg_split()` | PregSplitTest. Takes a compiled `Pcre`. |

## Differences

- A tag handler is a `TagHandler`: a function of `CreateArguments` (a
  tag class's `create()`) or a `HandlerFactory` object. PHP finds the
  arguments of `create()` by reflection; here the function takes them
  from `CreateArguments` (`body`, `name`, `tag_line`, `context`, the
  description factory, the resolvers, `service::<T>(alias)` and
  `parameter(name)`).
- `addService()` takes an `Arc<dyn Any + Send + Sync>` and needs an alias (PHP uses the service's class name when
  there is none).
- The `DescriptionFactory` is always made from the tag factory. A
  `DescriptionFactory`, `TypeResolver` or `FqsenResolver` added as a
  service is not used.
- `Tags\TemplateExtends` and `Tags\TemplateImplements` are their own
  structs, not subclasses of `Extends_` and `Implements_`.
- `InvalidTag::withError()` keeps the error; PHP also removes closures and
  resources from the error's backtrace, and a `Thrown` has no backtrace.
- `Formatter\AlignFormatter` pads with `saturating_sub`, so a tag name
  longer than the longest one gets no padding (PHP's `str_repeat()` would
  throw for a negative count; it cannot happen with upstream's
  formatter).
- `Author` checks the e-mail address with a local `php::validate_email()`
  (dot-atom local part of at most 64 bytes, domain labels of letters,
  digits and hyphens of at most 63 bytes, domain of at most 253 bytes).
  A quoted local part or an address literal is refused with an
  "Unsupported" error, as no test uses them.
- The Mockery doubles of the tests are real classes or small test doubles
  that answer the same.
- n/a (9): checks of PHP argument types that Rust types make impossible
  (`Source` line numbers 2, `DocBlock` tags 1, `registerTagHandler()`
  handler class names 3), the `InvalidTag` backtrace flattening (2) and
  `PregSplitTest::testPregSplitThrowsOnError` (an invalid pattern fails
  when it is compiled).
