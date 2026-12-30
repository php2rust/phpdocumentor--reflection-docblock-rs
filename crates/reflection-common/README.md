<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-phpdocumentor-reflection-common

A Rust port of [phpdocumentor/reflection-common](https://github.com/phpDocumentor/ReflectionCommon)
2.2.1 (`parity/packages.tsv`). Library name:
`php2rs_phpdocumentor_reflection_common`.

## Contract

| Upstream | Rust | Evidence |
| --- | --- | --- |
| `Fqsen` | `Fqsen` | FqsenTest (3). `new()` returns the `InvalidArgumentException` as a `Thrown`; `__toString()` is `Display`. |
| `Location` | `Location` | `new(line, 0)` is PHP's default column. |
| `Element`, `File`, `Project`, `ProjectFactory` | traits of the same names | Interfaces only. |
