# phpdocumentor-type-resolver

A Rust port of [phpdocumentor/type-resolver](https://github.com/phpDocumentor/TypeResolver)
2.1.0 (`parity/packages.tsv`). Library name: `type_resolver`.

## Contract

| Upstream | Rust | Evidence |
| --- | --- | --- |
| `Type`, `PseudoType`, `Types\*`, `PseudoTypes\*` | `Type` enum, one variant per class | Types and PseudoTypes tests (137). `__toString()` is `Display`; `instanceof` is `Type::instance_of()` (short class name) and the `is_*_type()` methods; `underlyingType()` is `underlying_type()`. |
| `AbstractList`, `AggregatedType` | `ListTypes`, `Aggregated` | `getIterator()`/`get()`/`contains()`: `aggregated_types()`, `aggregated_get()`, `aggregated_contains()`. |
| `Types\Callable_`, `CallableParameter` | `Callable`, `CallableParameter` | The three flags are `ParameterFlags`. |
| `Types\Context` | `Context` | ContextTest (4). Aliases are `(alias, namespace)` pairs in order. |
| `FqsenResolver` | `FqsenResolver` | FqsenResolverTest (6). |
| `TypeResolver` | `TypeResolver` | TypeResolverTest, CollectionResolverTest, IntegerRangeResolverTest, NumericResolverTest. Errors are `Thrown` (`InvalidArgumentException`, `RuntimeException`). `addKeyword()` takes a function that makes the `Type`. |
| `Types\ContextFactory` | not ported | Needs PHP's `token_get_all()` (12 tests pending). |

## Differences

- `Deprecation::trigger()` for a legacy nullable type (`?A|B`) does
  nothing: doctrine/deprecations is not ported. The resolved type is the
  same as upstream.
- n/a (3): a `Compound` of a non-`Type` (PHP `TypeError`) and the two
  `addKeyword()` checks for a class name; Rust types make them impossible.
