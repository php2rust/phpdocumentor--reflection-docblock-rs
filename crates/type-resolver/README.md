<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-phpdocumentor-type-resolver

A Rust port of [phpdocumentor/type-resolver](https://github.com/phpDocumentor/TypeResolver)
2.1.0 (`parity/packages.tsv`). Library name:
`php2rs_phpdocumentor_type_resolver`.

## Contract

| Upstream | Rust | Evidence |
| --- | --- | --- |
| `Type`, `PseudoType`, `Types\*`, `PseudoTypes\*` | `Type` enum, one variant per class | Types and PseudoTypes tests (137). `__toString()` is `Display`; `instanceof` is `Type::instance_of()` (short class name) and the `is_*_type()` methods; `underlyingType()` is `underlying_type()`. |
| `AbstractList`, `AggregatedType` | `ListTypes`, `Aggregated` | `getIterator()`/`get()`/`contains()`: `aggregated_types()`, `aggregated_get()`, `aggregated_contains()`. |
| `Types\Callable_`, `CallableParameter` | `Callable`, `CallableParameter` | The three flags are `ParameterFlags`. |
| `Types\Context` | `Context` | ContextTest (4). Aliases are `(alias, namespace)` pairs in order. |
| `FqsenResolver` | `FqsenResolver` | FqsenResolverTest (6). |
| `TypeResolver` | `TypeResolver` | TypeResolverTest, CollectionResolverTest, IntegerRangeResolverTest, NumericResolverTest. Errors are `Thrown` (`InvalidArgumentException`, `RuntimeException`). `addKeyword()` takes a function that makes the `Type`. |
| `Types\ContextFactory` | `ContextFactory` | ContextFactoryTest (12), and 15 sources recorded from PHP (`tests/data/context_factory.json`, `scripts/record.sh type-resolver context_factory`), and 1,000 generated ones (`context_factory_generated`). `createFromReflector()` takes a `Reflector` enum: a class, or a member given by its declaring class (`ReflectionClass`: namespace name and file name). `createForNamespace()` takes the file contents as bytes. |

## Checks against PHP

`tests/data` has the answers of PHP for the sources above. The generated types of the
crate `php2rs-phpdocumentor-reflection-docblock` test this crate too.

## Differences

See [docs/differences.md](https://github.com/php2rust/phpdocumentor--reflection-docblock-rs/blob/main/docs/differences.md).
Three upstream tests are not ported: Rust's types make their wrong arguments impossible.
