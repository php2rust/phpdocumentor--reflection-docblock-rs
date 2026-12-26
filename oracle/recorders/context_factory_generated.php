<?php
// ContextFactory::createForNamespace() on generated PHP sources, for
// crates/type-resolver/tests/context_factory_recorded_test.rs. The
// generator has a fixed seed. Output: as context_factory.php.
//
//   context_factory_generated.php [COUNT] [SEED]
declare(strict_types=1);

$src = '/work/upstream/phpdocumentor/type-resolver/src/Types/';
require $src . 'Context.php';
require $src . 'ContextFactory.php';

use phpDocumentor\Reflection\Types\ContextFactory;

mt_srand((int) ($argv[2] ?? 2612));

function pick(array $list)
{
    return $list[mt_rand(0, count($list) - 1)];
}

const NAMES = ['A', 'B', 'Foo', 'Foo\\Bar', '\\Foo\\Baz', 'é\\Ü', 'enum', 'self', 'A\\enum\\B', 'readonly', 'List\\Foo', 'match', 'namespace\\X', 'from', 'String', '_a1'];

function useStatement(): string
{
    $item = fn () => pick(NAMES) . pick(['', '', ' as ' . pick(['C', 'D', 'enum', 'é']), ' AS E', "\n  as /* x */ F"]);
    return pick(['use ', 'use ', 'USE ', "use\n", 'use/**/', 'use function ', 'use const '])
        . pick([$item, fn () => $item() . ', ' . $item(), fn () => pick(NAMES) . '\\{' . $item() . ', ' . $item() . pick(['', ',']) . '}',
            fn () => $item() . ',' . pick(NAMES) . '\\{' . $item() . '}', fn () => 'G\\{function f, const X, H}'])()
        . pick([';', ';', ';', ' ;', '']);
}

const PIECES = ["\$a = 'use X;';", '$b = "use {$x} Y;";', '$c = "a ${y} use Z;";', "// use Q;\n", '# use R;' . "\n", '/* use S; */', '/** use S2; */',
    'class C { use T; function f() { $g = function () use ($x) { return 1; }; } }', 'class D extends E { use T, U { T::a insteadof U; } }',
    'interface I {}', 'trait J { use K; }', 'enum L: string { case M = "m"; }', 'final readonly class N {}', '$o = new class { use P; };', 'echo Foo::class;',
    '$x->class;', '$x?->use;', 'Foo::trait();', '$f = fn($x) => $x;', 'function g() use ($a) {}', '$h = function () use ($a) {};', 'abstract class V {}',
    "\$i = <<<EOT\nuse W;\n{\$x} \${z}\nEOT;", "\$j = <<<'EOT'\nuse W2;\nEOT;", '?>use HTML;<?php ', '?><?= $x ?><b>use HTML2;</b><?php ', '{ }', '}', '{',
    '`use shell;`', 'if (true) { use InIf; }', '#[Attr(use: 1)]', 'const USE_X = 1;', 'goto a; a:', '$k = "\\"use M;\\"";', "\$l = 'it\\'s; use N;';", 'declare(strict_types=1);',
    'enum(1);', '$m = [1, 2];', '$n = "$x[0] $x->y";', 'function readonly() {}', '__halt_compiler();', 'namespace;', 'fn&($x) => 1;', "\$q = b'use X;';", '1.5; 1_000; 0x1F;', '@$x;', '\\'];

function source(): string
{
    $out = pick(["<?php\n", '<?php ', "<html><?php\n", '<?PHP ', '<?= 1; ', "#!/usr/bin/env php\n<?php "]);
    for ($i = mt_rand(1, 9); $i > 0; $i--) {
        $out .= pick([
            fn () => 'namespace ' . pick(['Foo', 'Foo\\Bar', 'Foo', 'é', 'Foo\\enum']) . pick([';', ';', ' {', ' ;']),
            fn () => useStatement(),
            fn () => useStatement(),
            fn () => useStatement(),
            fn () => pick(PIECES),
            fn () => pick(PIECES),
        ])() . pick(["\n", "\n", ' ', "\r\n", '']);
    }
    return $out;
}

$out = [];
$factory = new ContextFactory();
for ($i = (int) ($argv[1] ?? 1000); $i > 0; $i--) {
    $source = source();
    $namespace = pick(['Foo', 'Foo', 'Foo\\Bar', '', '\\Foo\\', 'é', 'Foo\\enum']);
    try {
        $context = $factory->createForNamespace($namespace, $source);
    } catch (Throwable) {
        continue;
    }
    $aliases = [];
    foreach ($context->getNamespaceAliases() as $alias => $fqnn) {
        $aliases[] = [(string) $alias, $fqnn];
    }
    $case = ['namespace' => $namespace, 'source' => $source, 'context_namespace' => $context->getNamespace(), 'aliases' => $aliases];
    $out[$source] = json_encode($case, JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
}
echo "[\n", implode(",\n", $out), "\n]\n";
