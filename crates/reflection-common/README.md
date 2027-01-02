<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-phpdocumentor-reflection-common

An unofficial Rust port of
[phpdocumentor/reflection-common](https://github.com/phpDocumentor/ReflectionCommon)
2.2.1: names and locations of PHP code elements, and the interfaces that the
phpDocumentor libraries share.

[Documentation](https://docs.rs/php2rs-phpdocumentor-reflection-common) ·
[Source](https://github.com/php2rust/phpdocumentor--reflection-docblock-rs/tree/main/crates/reflection-common) ·
[Original PHP package](https://github.com/phpDocumentor/ReflectionCommon)

```toml
[dependencies]
php2rs-phpdocumentor-reflection-common = "0.1.0"
```

```rust
use php2rs_phpdocumentor_reflection_common::{Fqsen, Location};

let method = Fqsen::new(r"\App\Mailer::send()")?;
assert_eq!(method.get_name(), "send");
assert_eq!(method.to_string(), r"\App\Mailer::send()");
assert!(Fqsen::new("not a name").is_err());

assert_eq!(Location::new(12, 0).get_line_number(), 12);
```

Not affiliated with or endorsed by the phpDocumentor project. MIT, as the
original: see LICENSE and LICENSE-UPSTREAM for the licenses and copyright
notices.

## Contract

| Upstream | Rust | Evidence |
| --- | --- | --- |
| `Fqsen` | `Fqsen` | FqsenTest (3). `new()` returns the `InvalidArgumentException` as a `Thrown`; `__toString()` is `Display`. |
| `Location` | `Location` | `new(line, 0)` is PHP's default column. |
| `Element`, `File`, `Project`, `ProjectFactory` | traits of the same names | Interfaces only. |
