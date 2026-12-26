<?php
// Records PHP's answers for generated PHPDoc types and doc comments: the
// class and the text of each type, the parts of each doc comment, its tags
// (class, name, text, type, description template, exception) and the
// serialized comment. The generator has a fixed seed.
//
// Output: {types: [...], doc_blocks: [...]}, one case per line.
//
//   doc_blocks.php [COUNT] [SEED]
declare(strict_types=1);

$upstream = __DIR__ . '/../../upstream';
spl_autoload_register(function (string $class) use ($upstream): void {
    $map = [
        'phpDocumentor\\Reflection\\' => ['phpdocumentor/reflection-docblock/src', 'phpdocumentor/type-resolver/src', 'phpdocumentor/reflection-common/src'],
        'PHPStan\\PhpDocParser\\' => ['phpstan/phpdoc-parser/src'],
        'Webmozart\\Assert\\' => ['webmozart/assert/src'],
        'Doctrine\\Deprecations\\' => ['doctrine/deprecations/src'],
    ];
    foreach ($map as $prefix => $dirs) {
        foreach (str_starts_with($class, $prefix) ? $dirs : [] as $dir) {
            $file = "$upstream/$dir/" . str_replace('\\', '/', substr($class, strlen($prefix))) . '.php';
            if (is_file($file)) {
                require $file;
                return;
            }
        }
    }
});

use phpDocumentor\Reflection\DocBlock\Serializer;
use phpDocumentor\Reflection\DocBlock\Tags\{BaseTag, InvalidTag, TagWithType};
use phpDocumentor\Reflection\DocBlockFactory;
use phpDocumentor\Reflection\TypeResolver;
use phpDocumentor\Reflection\Types\Context;

$count = (int) ($argv[1] ?? 1500);
mt_srand((int) ($argv[2] ?? 2612));

function chance(int $percent): bool
{
    return mt_rand(1, 100) <= $percent;
}

function pick(array $list)
{
    return $list[mt_rand(0, count($list) - 1)];
}

function many(int $min, int $max, callable $make, string $glue): string
{
    $parts = [];
    for ($i = mt_rand($min, $max); $i > 0; $i--) {
        $parts[] = $make();
    }
    return implode($glue, $parts);
}

const KEYWORDS = ['string', 'class-string', 'interface-string', 'html-escaped-string', 'lowercase-string', 'numeric-string',
    'non-empty-string', 'numeric', 'trait-string', 'enum-string', 'int', 'integer', 'positive-int', 'bool', 'boolean', 'real', 'float',
    'double', 'object', 'mixed', 'array', 'callable-array', 'array-key', 'non-empty-array', 'resource', 'void', 'null', 'scalar',
    'callback', 'callable', 'callable-string', 'false', 'true', 'literal-string', 'self', '$this', 'static', 'parent', 'iterable',
    'never', 'never-return', 'no-return', 'list', 'non-empty-list', 'non-falsy-string', 'non-negative-int', 'non-zero-int', 'STRING',
    'Array', 'decimal-int-string'];
const NAMES = ['Foo', '\\Foo', '\\Foo\\Bar', 'Al', 'Al\\Sub', 'm\\Baz', 'Foo_1', 'namespace\\X', 'é\\Ü', '\\', 'A\\\\B', 'Foo\\', '0', 'T',
    'Foo-bar', '\\Foo::bar()', 'Mockery\\m'];

function type(int $depth): string
{
    if ($depth <= 0 || chance(25)) {
        return chance(65) ? pick(KEYWORDS) : pick(NAMES);
    }
    $sub = fn () => type($depth - 1);
    switch (mt_rand(0, 17)) {
        case 0:
        case 1:
            return many(2, 3, $sub, pick(['|', ' | ', '&', '|']));
        case 2:
            return '?' . $sub();
        case 3:
            return $sub() . '[]';
        case 4:
            return '(' . $sub() . ')' . pick(['', '[]']);
        case 5:
        case 6:
            return pick(['array', 'non-empty-array', 'iterable', 'list', 'non-empty-list', 'Array']) . '<' . many(1, chance(90) ? 2 : 3, $sub, ', ') . '>';
        case 7:
            return pick(['class-string', 'interface-string', 'trait-string', 'enum-string', 'key-of', 'value-of', 'properties-of',
                'public-properties-of', 'protected-properties-of', 'private-properties-of', 'int-mask', 'int-mask-of', 'static', 'self'])
                . '<' . many(1, chance(80) ? 1 : 2, $sub, ', ') . '>';
        case 8:
            return 'int<' . pick(['0', 'min', '-5', '1']) . pick([', ', ',']) . pick(['max', '10', '99']) . '>';
        case 9:
            return pick(['Foo', '\\ArrayObject', 'Al', 'string', '$this', 'parent', 'object']) . '<' . many(1, 3, $sub, ', ') . '>';
        case 10:
            return pick(['array', 'list', 'non-empty-array', 'object']) . '{' . many(0, 3, fn () => (chance(70)
                ? pick(['a', '0', "'b c'", '"d"', '12', 'Foo::BAR', 'e-f']) . pick(['', '?']) . ': ' : '') . type($depth - 1), ', ') . pick(['', '', ', ...']) . '}';
        case 11:
            return pick(['callable', 'Closure', '\\Closure', 'pure-callable', 'Al']) . '(' . many(0, 3, fn () => type($depth - 1)
                . pick(['', ' $x', ' &$y', ' ...$z', '=', ' $w=', '...']), ', ') . ')' . (chance(85) ? ': ' . $sub() : '');
        case 12:
            return pick(['1', '-1', '+3', '1_000', '0x1F', '0b11', '017', '1.5', '-2.50', '1e3', "'text'", '"t\\"x"', "'it\\'s'", '99999999999999999999', '.5', '6.']);
        case 13:
            return pick(['Foo', 'self', '\\Foo\\Bar', 'Al', 'static', 'é']) . '::' . pick(['BAR', 'BAR_*', '*', 'class', 'x']);
        case 14:
            return '(' . pick(['$a', 'T', $sub()]) . ' is ' . pick(['', 'not ']) . $sub() . ' ? ' . $sub() . ' : ' . $sub() . ')';
        case 15:
            return pick(['T', 'Foo', 'Al']) . '[' . $sub() . ']';
        case 16:
            return $sub() . pick(['|', '&', '<', '>', ' ', ',', '{', ')', '|null', '&Foo', '...']) . $sub();
        default:
            return '?' . $sub() . '|' . $sub();
    }
}

const WORDS = ['Lorem', 'ipsum', 'dolor.', 'sit', 'amet,', '{@see Foo}', '{@link http://x.y text}', '{@inheritDoc}', '{@}', '{}', '{', '}', '%s',
    '100%', '{@internal a {@see b} c}', '{ @x }', 'é', '日本', '0', '@at', 'a@b.c', '...', '.', '*', '**', '*/', '/**', "\t", '#@+', '#@-',
    '{@todo {} }', '{@link', '$var', '<b>', '\\n', '-', '{@example a.php}', '{@*}', '&$ref', '1.0', '{@param int $x}'];

function text(int $max): string
{
    if (chance(8)) {
        return many(3, 14, fn () => pick(['{', '{', '}', '}', '@', 'a', '{@', '{@x ', '{}', '{@}', '*', ' ']), '');
    }
    return many(0, $max, fn () => pick(WORDS), pick([' ', ' ', '  ', '']));
}

function tag(): string
{
    $name = pick(['param', 'var', 'return', 'property', 'property-read', 'property-write', 'method', 'mixin', 'extends', 'implements',
        'template', 'template-covariant', 'template-extends', 'template-implements', 'throws', 'author', 'covers', 'deprecated', 'link',
        'see', 'since', 'source', 'uses', 'version', 'custom', 'My\\Tag', 'x:y', 'example', 'Param', 'é', 'phpstan-param', '-', '']);
    $variable = pick(['$a', '$b_1', '&$a', '...$a', '&...$rest', '$é', 'a', '$', '$this', '$a->b', '']);
    $body = match ($name) {
        'param', 'var', 'property', 'property-read', 'property-write' => (chance(90) ? type(2) . ' ' : '') . $variable . ' ' . text(4),
        'return', 'throws', 'mixin', 'extends', 'implements', 'template-extends', 'template-implements' => type(2) . ' ' . text(4),
        'method' => pick(['', 'static ', 'static static ']) . (chance(70) ? type(1) . ' ' : '') . pick(['name', 'do_it', 'é', '$x', 'a b'])
            . (chance(90) ? '(' . many(0, 3, fn () => (chance(70) ? type(1) . ' ' : '') . pick(['$a', '&$b', '...$c', 'd', '$e = 1', "\$f = 'x'", '$g = null',
                '$h = []', '$i = Foo::BAR', '$j = array(1, 2)', '$k = -1.5', '$l = [\'a\' => 1]', '$m = true']), ', ') . ')' : '') . ' ' . text(3),
        'template', 'template-covariant' => pick(['T', 'TKey', '', 'é', '$x', 'T-x']) . pick(['', ' of ' . type(1), ' of', ' as Foo'])
            . pick(['', ' = ' . type(1)]) . ' ' . text(3),
        'author' => pick(['Name', 'Näme Last', '', 'A <b>']) . pick([' <a@b.c>', ' <"q q"@x.org>', ' <x@[127.0.0.1]>', ' <bad>', '<a.@b.c>', ' <a@b>', '',
            ' <0>', ' <a@b.c> more', ' < a@b.co >', ' <é@b.c>', ' <a@-b.c>', ' <a@b.c1>']) ,
        'covers', 'uses' => pick(['Foo', '\\Foo::bar()', 'Foo::bar', '::baz', 'foo()', 'Al\\X', 'é', 'Foo::$a', '0', '', 'A\\\\B', 'Al::x']) . ' ' . text(3),
        'see' => pick(['Foo', '\\Foo::bar()', 'http://a.b/c', 'https://x', 'Foo::$a', '', 'foo()', 'ftp://a.b', 'Al::X', '1', '0', 'é::a']) . ' ' . text(3),
        'since', 'version', 'deprecated' => pick(['1.0', '1.2.3-beta', '2', 'v1', '$Id$', '$Revision: 1$', 'GIT: abc', '', '1.0.', '@x', '0', '1.0@x', 'a: b']) . ' ' . text(3),
        'source' => pick(['1', '1 2', '5 text', 'a', '', '-1', '0', '1 0', '01 002', '99999999999999999999']) . ' ' . text(3),
        'link' => pick(['http://a.b', 'x', '', 'http://é']) . ' ' . text(3),
        default => text(4),
    };
    return '@' . $name . pick([' ', ' ', '  ', "\n  ", '', '(']) . $body;
}

function comment(): string
{
    $lines = [];
    for ($i = mt_rand(0, 3); $i > 0; $i--) {
        array_push($lines, text(6), ...(chance(50) ? [''] : []));
    }
    for ($i = mt_rand(0, 4); $i > 0; $i--) {
        array_push($lines, tag(), ...(chance(20) ? ['   ' . text(4)] : []), ...(chance(10) ? [''] : []));
    }
    if (count($lines) === 1 && chance(60)) {
        return '/** ' . $lines[0] . pick([' */', '*/']);
    }
    $eol = pick(["\n", "\n", "\n", "\r\n", "\r"]);
    return pick(['/**', '/**', '']) . $eol . implode($eol, array_map(fn ($l) => pick([' * ', ' * ', '     * ', ' *', '']) . $l, $lines)) . $eol . ' */';
}

function exception(Throwable $e): array
{
    return ['throws' => get_class($e), 'message' => $e->getMessage()];
}

$context = new Context('My\\Space', ['Al' => 'Vendor\\Alias', 'm' => '\\Mockery']);
$line = fn (array $case) => json_encode($case, JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_INVALID_UTF8_SUBSTITUTE);
$short = fn (object $o) => substr(strrchr(get_class($o), '\\'), 1);

$resolver = new TypeResolver();
$types = [];
for ($i = 0; $i < $count; $i++) {
    $text = type(3);
    try {
        $type = $resolver->resolve($text, $context);
        $case = ['class' => $short($type), 'text' => (string) $type];
    } catch (Throwable $e) {
        $case = exception($e);
    }
    $types[$text] = $line(['type' => $text] + $case);
}

$factory = DocBlockFactory::createInstance();
$blocks = [];
for ($i = 0; $i < $count; $i++) {
    $text = comment();
    $options = [mt_rand(0, 2), pick([' ', "\t", '  ']), chance(50), pick([null, null, 20, 40, 1]), pick(["\n", "\n", "\r\n"])];
    try {
        $block = $factory->create($text, $context);
        $tags = [];
        foreach ($block->getTags() as $tag) {
            $row = [$short($tag), $tag->getName(), (string) $tag];
            $row[] = $tag instanceof TagWithType && $tag->getType() !== null ? (string) $tag->getType() : null;
            $row[] = $tag instanceof BaseTag && $tag->getDescription() !== null ? $tag->getDescription()->getBodyTemplate() : null;
            if ($tag instanceof InvalidTag && $tag->getException() !== null) {
                $row[] = get_class($tag->getException());
                $row[] = $tag->getException()->getMessage();
            }
            $tags[] = $row;
        }
        $serializer = new Serializer($options[0], $options[1], $options[2], $options[3], null, $options[4]);
        $case = [
            'summary' => $block->getSummary(),
            'description' => $block->getDescription()->getBodyTemplate(),
            'rendered' => (string) $block->getDescription(),
            'inline' => array_map(fn ($t) => [$short($t), (string) $t], $block->getDescription()->getTags()),
            'template' => [$block->isTemplateStart(), $block->isTemplateEnd()],
            'tags' => $tags,
            'options' => $options,
            'serialized' => $serializer->getDocComment($block),
        ];
    } catch (Throwable $e) {
        $case = exception($e);
    }
    $blocks[$text] = $line(['comment' => $text] + $case);
}
echo "{\"types\": [\n", implode(",\n", $types), "\n],\n\"doc_blocks\": [\n", implode(",\n", $blocks), "\n]}\n";
