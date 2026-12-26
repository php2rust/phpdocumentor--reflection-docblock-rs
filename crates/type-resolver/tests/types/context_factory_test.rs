//! Port of ContextFactoryTest.php.
//!
//! The test reads its own source file; `tests/data/ContextFactoryTest.php`
//! is a copy of it. A reflector is given by the declaring class of the
//! test (its namespace and that file).
//!
//! Upstream: phpdocumentor/type-resolver tests/unit/Types/ContextFactoryTest.php

use std::fs;
use std::path::PathBuf;

use php2rs_phpdocumentor_type_resolver::{Context, ContextFactory, ReflectionClass, Reflector};

const NAMESPACE: &str = "phpDocumentor\\Reflection\\Types";

fn file() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("data")
        .join("ContextFactoryTest.php")
}

/// `new ReflectionClass($this)`.
fn this() -> ReflectionClass {
    ReflectionClass {
        namespace_name: NAMESPACE.to_owned(),
        file_name: Some(file()),
    }
}

fn assert_namespace_aliases_from(context: &Context) {
    let mut expected: Vec<(String, String)> = [
        ("m", "phpDocumentor\\Reflection\\Fqsen"),
        ("DocBlock", "phpDocumentor\\Reflection\\DocBlock"),
        ("Tag", "phpDocumentor\\Reflection\\DocBlock\\Tag"),
        ("phpDocumentor", "phpDocumentor"),
        ("TestCase", "PHPUnit\\Framework\\TestCase"),
        ("Assert", "PHPUnit\\Framework\\Assert"),
        ("e", "PHPUnit\\Framework\\Exception"),
        ("ReflectionClass", "ReflectionClass"),
        ("ReflectionMethod", "ReflectionMethod"),
        ("ReflectionProperty", "ReflectionProperty"),
        ("ReflectionClassConstant", "ReflectionClassConstant"),
        ("ReflectionParameter", "ReflectionParameter"),
        ("stdClass", "stdClass"),
    ]
    .into_iter()
    .map(|(alias, name)| (alias.to_owned(), name.to_owned()))
    .collect();

    let mut actual = context.get_namespace_aliases().to_vec();

    // sort so that order differences don't break it
    expected.sort_by(|a, b| a.1.cmp(&b.1));
    actual.sort_by(|a, b| a.1.cmp(&b.1));

    assert_eq!(expected, actual);
}

#[test]
fn testCreateFromClassReflection() {
    let fixture = ContextFactory::new();
    let context = fixture
        .create_from_reflector(&Reflector::Class(this()))
        .unwrap();

    assert_eq!(NAMESPACE, context.get_namespace());
    assert_namespace_aliases_from(&context);
}

#[test]
fn testCreateFromMethodReflection() {
    let fixture = ContextFactory::new();
    let context = fixture
        .create_from_reflector(&Reflector::Method(this()))
        .unwrap();

    assert_eq!(NAMESPACE, context.get_namespace());
    assert_namespace_aliases_from(&context);
}

#[test]
fn testCreateFromPropertyReflection() {
    let fixture = ContextFactory::new();
    let context = fixture
        .create_from_reflector(&Reflector::Property(this()))
        .unwrap();

    assert_eq!(NAMESPACE, context.get_namespace());
    assert_namespace_aliases_from(&context);
}

#[test]
fn testCreateFromClassConstantReflection() {
    let fixture = ContextFactory::new();
    let context = fixture
        .create_from_reflector(&Reflector::ClassConstant(this()))
        .unwrap();

    assert_eq!(NAMESPACE, context.get_namespace());
    assert_namespace_aliases_from(&context);
}

#[test]
fn testCreateFromParameterReflection() {
    let fixture = ContextFactory::new();
    // `fn($param) => $param` in a method: its scope is the test class.
    let context = fixture
        .create_from_reflector(&Reflector::Parameter {
            name: "param".to_owned(),
            declaring_class: Some(this()),
        })
        .unwrap();

    assert_eq!(NAMESPACE, context.get_namespace());
    assert_namespace_aliases_from(&context);
}

#[test]
fn testReadsNamespaceFromProvidedNamespaceAndContent() {
    let fixture = ContextFactory::new();
    let context = fixture.create_for_namespace(NAMESPACE, &fs::read(file()).unwrap());

    assert_eq!(NAMESPACE, context.get_namespace());
}

#[test]
fn testReadsAliasesFromProvidedNamespaceAndContent() {
    let fixture = ContextFactory::new();
    let context = fixture.create_for_namespace(NAMESPACE, &fs::read(file()).unwrap());

    assert_namespace_aliases_from(&context);
}

#[test]
fn testTraitUseIsNotDetectedAsNamespaceUse() {
    let php = "<?php declare(strict_types=1);
                namespace Foo;

                trait FooTrait {}

                class FooClass {
                    use FooTrait;
                }
            ";

    let fixture = ContextFactory::new();
    let context = fixture.create_for_namespace("Foo", php.as_bytes());

    assert_eq!(context.get_namespace_aliases(), []);
}

#[test]
fn testAllOpeningBracesAreCheckedWhenSearchingForEndOfClass() {
    let php = r#"<?php declare(strict_types=1);
                namespace Foo;

                trait FooTrait {}
                trait BarTrait {}

                class FooClass {
                    use FooTrait;

                    public function bar()
                    {
                        echo "{$baz}";
                        echo "${baz}";
                    }
                }

                class BarClass {
                    use BarTrait;

                    public function bar()
                    {
                        echo "{$baz}";
                        echo "${baz}";
                    }
                }
            "#;

    let fixture = ContextFactory::new();
    let context = fixture.create_for_namespace("Foo", php.as_bytes());

    assert_eq!(context.get_namespace_aliases(), []);
}

#[test]
fn testTraitContainsClosureWithUseStatement() {
    let php = "<?php declare(strict_types=1);
                namespace Foo;

                trait FooTrait {
                    protected function check(array $data, string $key) : void
                    {
                        array_walk($data, function(&$item) use ($key) {
                            // update item based on the key
                        });
                    }
                }

                class FooClass {
                    use FooTrait;
                }
            ";

    let fixture = ContextFactory::new();
    let context = fixture.create_for_namespace("Foo", php.as_bytes());

    assert_eq!(context.get_namespace_aliases(), []);
}

#[test]
fn testEmptyFileName() {
    let fixture = ContextFactory::new();
    // `stdClass`: an internal class has no file.
    let context = fixture
        .create_from_reflector(&Reflector::Class(ReflectionClass::default()))
        .unwrap();

    assert_eq!(context.get_namespace_aliases(), []);
}

#[test]
fn testEvalDClass() {
    let fixture = ContextFactory::new();
    // A class made by `eval()`: its file name is not a file.
    let context = fixture
        .create_from_reflector(&Reflector::Class(ReflectionClass {
            namespace_name: "Foo".to_owned(),
            file_name: Some(PathBuf::from("ContextFactoryTest.php(171) : eval()'d code")),
        }))
        .unwrap();

    assert_eq!(context.get_namespace_aliases(), []);
}
