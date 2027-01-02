<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-phpdocumentor-type-resolver

An unofficial Rust port of
[phpdocumentor/type-resolver](https://github.com/phpDocumentor/TypeResolver)
2.1.1: PHPDoc type expressions such as `array<string, Foo>` to type values,
with the full names of the classes.

[Documentation](https://docs.rs/php2rs-phpdocumentor-type-resolver) ·
[Source](https://github.com/php2rust/phpdocumentor--reflection-docblock-rs/tree/main/crates/type-resolver) ·
[Original PHP package](https://github.com/phpDocumentor/TypeResolver)

```toml
[dependencies]
php2rs-phpdocumentor-type-resolver = "0.1.0"
```

```rust
use php2rs_phpdocumentor_type_resolver::{Context, Type, TypeResolver};

// The namespace and the `use` statements of the PHP file.
let uses = vec![("Uuid".to_owned(), r"Ramsey\Uuid\Uuid".to_owned())];
let context = Context::new(r"App\Model", uses);

let resolver = TypeResolver::default();
let ty = resolver.resolve("array<int, Uuid>|null", Some(&context))?;
assert!(matches!(ty, Type::Compound(_)));
assert_eq!(ty.to_string(), r"array<int, \Ramsey\Uuid\Uuid>|null");
```

Not affiliated with or endorsed by the phpDocumentor project. MIT, as the
original: see LICENSE and LICENSE-UPSTREAM for the licenses and copyright
notices.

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
