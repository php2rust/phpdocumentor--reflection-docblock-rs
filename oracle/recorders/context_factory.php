<?php
// ContextFactory::createForNamespace() on PHP sources that reach the edges
// of PHP's tokenizer, for crates/type-resolver/tests/context_factory_recorded_test.rs.
// Output: [{namespace, source, aliases: [[alias, fqnn], ...]}, ...]
declare(strict_types=1);

$src = '/work/upstream/phpdocumentor/type-resolver/src/Types/';
require $src . 'Context.php';
require $src . 'ContextFactory.php';

use phpDocumentor\Reflection\Types\ContextFactory;

$cases = [
    ['Foo', "<?php\nnamespace Foo;\nuse A\\{B, C as D, E\\F};\nuse function G\\h;\nuse const I\\J;\nuse K, L\\M as N;\n"],
    ['Foo', "<?php\nnamespace Foo;\nuse A\\B\\{C, D};\nuse \\E\\F;\nuse G as H;\nuse G as I;\nuse X\\G;\n"],
    ['Foo', "<?php\nnamespace Foo;\n\$x->class;\nuse A;\n\$y?->trait;\nuse B;\n"],
    ['Foo', "<?php\nnamespace Foo;\necho Bar::class;\nuse A;\nfunction f() {}\nuse B;\n"],
    ['Foo', "<?php\nnamespace Foo;\nuse namespace\\A;\nuse self, parent, true;\nuse enum;\nuse readonly;\nuse from;\n"],
    ['Foo', "<?php\nnamespace Foo;\nenum E { case A; }\nuse A;\ninterface I { }\nuse B;\n"],
    ['Foo', "<?php\nnamespace Foo;\nclass C { function f() { return \"{\$a} \${b} {\$c->d}\"; } }\nuse A;\n\$h = <<<EOT\n{\$x} \${y}\nEOT;\nuse B;\n"],
    ['Bar', "<?php\nnamespace Foo { use A; }\nnamespace Bar { use B; use C\\D; }\nnamespace { use E; }\n"],
    ['', "<?php\nuse A\\B;\nnamespace Foo;\nuse C;\n"],
    ['Foo', "<html><?php namespace Foo; ?>use Bad;<?php use Good; // use Comment;\n/* use Comment2; */ use Last;"],
    ['Foo', "<?php\nnamespace Foo;\n\$f = function () use (\$a) { };\nuse A;\n"],
    ['\\Foo\\', "<?php\nnamespace Foo;\nuse A;\n"],
    ['Foo', "<?php\nnamespace Foo;\nuse A\\{B, C};\nuse D\\{E as F};\nuse G\\{H as I, J};\n"],
    ['Foo', "<?php\nnamespace Foo;\nuse A, B, C as D;\nuse List\\Foo;\nuse Array;\n"],
];

$out = [];
$factory = new ContextFactory();
foreach ($cases as [$namespace, $source]) {
    $context = $factory->createForNamespace($namespace, $source);
    $aliases = [];
    foreach ($context->getNamespaceAliases() as $alias => $fqnn) {
        $aliases[] = [(string) $alias, $fqnn];
    }
    $out[] = ['namespace' => $namespace, 'source' => $source, 'context_namespace' => $context->getNamespace(), 'aliases' => $aliases];
}
$file = '/work/crates/type-resolver/tests/data/ContextFactoryTest.php';
$context = $factory->createForNamespace('phpDocumentor\Reflection\Types', file_get_contents($file));
$aliases = [];
foreach ($context->getNamespaceAliases() as $alias => $fqnn) {
    $aliases[] = [(string) $alias, $fqnn];
}
$out[] = ['namespace' => 'phpDocumentor\Reflection\Types', 'source' => null, 'context_namespace' => $context->getNamespace(), 'aliases' => $aliases];
echo json_encode($out, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE), "\n";
