<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-phpdocumentor-reflection-docblock

An unofficial Rust port of
[phpdocumentor/reflection-docblock](https://github.com/phpDocumentor/ReflectionDocBlock)
6.0.3: the summary, description and tags of a PHP doc comment.

[Documentation](https://docs.rs/php2rs-phpdocumentor-reflection-docblock) ·
[Source](https://github.com/php2rust/phpdocumentor--reflection-docblock-rs/tree/main/crates/reflection-docblock) ·
[Original PHP package](https://github.com/phpDocumentor/ReflectionDocBlock)

```toml
[dependencies]
php2rs-phpdocumentor-reflection-docblock = "0.1.0"
```

```rust
use php2rs_phpdocumentor_reflection_docblock::DocBlockFactory;

let comment = r"/**
 * Sends a message.
 *
 * @param string $text The text.
 * @return bool
 */";
let factory = DocBlockFactory::create_instance(Vec::new())?;
let docblock = factory.create(comment, None, None)?;

assert_eq!(docblock.get_summary(), "Sends a message.");
assert!(docblock.has_tag("return"));
let parameters = docblock.get_tags_with_type_by_name("param");
assert_eq!(parameters[0].get_type().expect("a type").to_string(), "string");
```

Not affiliated with or endorsed by the phpDocumentor project. MIT, as the
original: see LICENSE and LICENSE-UPSTREAM for the licenses and copyright
notices.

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

## Checks against PHP

`tests/data/doc_blocks.json` has PHP's answers for generated types and doc comments
(`scripts/record.sh reflection-docblock doc_blocks`): the text and the class of each type,
the parts and the tags of each comment, and the serialized comment.

## Differences

See [docs/differences.md](https://github.com/php2rust/phpdocumentor--reflection-docblock-rs/blob/main/docs/differences.md).
Nine upstream tests are not ported: seven give arguments of a wrong PHP type, which Rust's
types make impossible, and two look at the backtrace of an exception. The Mockery doubles of the
other tests are real classes or small test doubles that answer the same.
