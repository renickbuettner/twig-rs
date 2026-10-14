<?php
// Mode "parse": {"mode":"parse","profile":"default"|"fixtures","cases":[{"name":"index.twig","code":"..."}]}
// Output: {"results":[{"dump":"...","deprecations":[...]} | {"error":"Class: message"}]}
// The dump format is specified in crates/twig/src/ast/dump.rs.

use Twig\Environment;
use Twig\Loader\ArrayLoader;
use Twig\Node\Node;
use Twig\Source;

function parse_dump_string(string $s): string
{
    $j = json_encode($s, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_INVALID_UTF8_SUBSTITUTE | JSON_PARTIAL_OUTPUT_ON_ERROR);
    return $j === false ? '"<unencodable>"' : $j;
}

function parse_dump_value(mixed $v): string
{
    if ($v === null) return 'null';
    if (is_bool($v)) return $v ? 'true' : 'false';
    if (is_int($v)) return (string) $v;
    if (is_float($v)) return 'float(0x' . bin2hex(pack('E', $v)) . ')';
    if (is_string($v)) return parse_dump_string($v);
    if (is_array($v)) {
        $parts = [];
        if (array_is_list($v)) {
            foreach ($v as $item) $parts[] = parse_dump_value($item);
            return '[' . implode(', ', $parts) . ']';
        }
        foreach ($v as $k => $item) $parts[] = parse_dump_string((string) $k) . ': ' . parse_dump_value($item);
        return '{' . implode(', ', $parts) . '}';
    }
    if ($v instanceof \Twig\TwigFilter) return 'filter(' . parse_dump_string($v->getName()) . ')';
    if ($v instanceof \Twig\TwigFunction) return 'function(' . parse_dump_string($v->getName()) . ')';
    if ($v instanceof \Twig\TwigTest) return 'test(' . parse_dump_string($v->getName()) . ')';
    return 'object(' . get_debug_type($v) . ')';
}

function parse_dump_node(Node $node, int $level, string &$out): void
{
    static $attrsProp = null, $nodesProp = null;
    $attrsProp ??= new \ReflectionProperty(Node::class, 'attributes');
    $nodesProp ??= new \ReflectionProperty(Node::class, 'nodes');
    $pad = str_repeat('  ', $level);
    $out .= $pad . (new \ReflectionClass($node))->getShortName() . ' line=' . $node->getTemplateLine();
    $tag = $node->getNodeTag();
    if ($tag !== null && $tag !== '') $out .= ' tag=' . $tag;
    $doc = $node->getDocumentation();
    if ($doc !== null) $out .= ' doc=' . parse_dump_string($doc);
    $out .= "\n";
    $attrs = $attrsProp->getValue($node);
    ksort($attrs, SORT_STRING);
    foreach ($attrs as $name => $value) {
        if ($value instanceof Node) {
            $out .= $pad . '  attr ' . $name . " =\n";
            parse_dump_node($value, $level + 2, $out);
        } else {
            $out .= $pad . '  attr ' . $name . ' = ' . parse_dump_value($value) . "\n";
        }
    }
    foreach ($nodesProp->getValue($node) as $key => $child) {
        $out .= $pad . '  node ' . $key . " =\n";
        parse_dump_node($child, $level + 2, $out);
    }
}

/** Builds an environment whose parse-time AST is only touched by the CorrectnessNodeVisitor. */
function parse_environment(string $profile): Environment
{
    $twig = new Environment(new ArrayLoader([]), ['autoescape' => false, 'optimizations' => 0, 'cache' => false]);
    if ($profile === 'fixtures') {
        static $test = null;
        if ($test === null) {
            if (!class_exists('PHPUnit\Framework\TestCase', false)) {
                eval('namespace PHPUnit\Framework; abstract class TestCase { public function __construct(...$a) {} }');
            }
            require_once '/twig/tests/IntegrationTest.php';
            $test = new \Twig\Tests\IntegrationTest();
        }
        $call = static fn (string $m) => (new \ReflectionMethod($test, $m))->invoke($test);
        $twig->addGlobal('global', 'global');
        foreach ($call('getRuntimeLoaders') as $l) $twig->addRuntimeLoader($l);
        foreach ($call('getExtensions') as $e) $twig->addExtension($e);
        foreach ($call('getUndefinedFilterCallbacks') as $c) $twig->registerUndefinedFilterCallback($c);
        foreach ($call('getUndefinedFunctionCallbacks') as $c) $twig->registerUndefinedFunctionCallback($c);
        foreach ($call('getUndefinedTestCallbacks') as $c) $twig->registerUndefinedTestCallback($c);
        foreach ($call('getUndefinedTokenParserCallbacks') as $c) $twig->registerUndefinedTokenParserCallback($c);
    }
    $set = (new \ReflectionProperty($twig, 'extensionSet'))->getValue($twig);
    $set->getNodeVisitors();
    $prop = new \ReflectionProperty(\Twig\ExtensionSet::class, 'visitors');
    $prop->setValue($set, array_values(array_filter(
        $prop->getValue($set),
        static fn ($v) => $v instanceof \Twig\NodeVisitor\CorrectnessNodeVisitor
    )));
    return $twig;
}

function run_parse(array $in): void
{
    $results = [];
    foreach ($in['cases'] as $case) {
        $GLOBALS['__deprecations'] = [];
        try {
            $twig = parse_environment($in['profile'] ?? 'default');
            $module = $twig->parse($twig->tokenize(new Source($case['code'], $case['name'] ?? 'index.twig')));
            $out = '';
            parse_dump_node($module, 0, $out);
            $results[] = ['dump' => $out, 'deprecations' => $GLOBALS['__deprecations']];
        } catch (\Throwable $e) {
            $results[] = ['error' => get_class($e) . ': ' . $e->getMessage(), 'deprecations' => $GLOBALS['__deprecations']];
        }
    }
    echo json_encode(['results' => $results], JSON_INVALID_UTF8_SUBSTITUTE);
}

/**
 * Templates of a fixture exactly as IntegrationTestCase::assembleTests()/parseTemplates() extract them
 * (including the newline after the `--TEMPLATE--` marker), or null if the fixture is not valid.
 */
function parse_fixture_templates(string $test): ?array
{
    if (preg_match('/--TEST--\s*(.*?)\s*(?:--CONDITION--\s*(.*))?\s*(?:--DEPRECATION--\s*(.*?))?\s*((?:--TEMPLATE(?:\(.*?\))?--(?:.*?))+)\s*(?:--DATA--\s*(.*))?\s*--EXCEPTION--\s*(.*)/sx', $test, $match)) {
        $block = $match[4];
    } elseif (preg_match('/--TEST--\s*(.*?)\s*(?:--CONDITION--\s*(.*))?\s*(?:--DEPRECATION--\s*(.*?))?\s*((?:--TEMPLATE(?:\(.*?\))?--(?:.*?))+)--DATA--.*?--EXPECT--.*/s', $test, $match)) {
        $block = $match[4];
    } else {
        return null;
    }
    $templates = [];
    preg_match_all('/--TEMPLATE(?:\((.*?)\))?--(.*?)(?=\-\-TEMPLATE|$)/s', $block, $matches, \PREG_SET_ORDER);
    foreach ($matches as $m) {
        $templates[$m[1] ?: 'index.twig'] = $m[2];
    }
    return $templates;
}

/** Mode "parse" with "fixtures_dir": parses every template of every fixture (profile "fixtures"). */
function run_parse_fixtures(string $dir): void
{
    $dir = realpath($dir);
    $files = [];
    foreach (new \RecursiveIteratorIterator(new \RecursiveDirectoryIterator($dir), \RecursiveIteratorIterator::LEAVES_ONLY) as $file) {
        if (preg_match('/\.test$/', (string) $file)) $files[] = $file->getRealpath();
    }
    sort($files);
    $results = [];
    foreach ($files as $path) {
        $templates = parse_fixture_templates(file_get_contents($path));
        if ($templates === null) continue;
        $rel = str_replace($dir . '/', '', $path);
        foreach ($templates as $name => $code) {
            $GLOBALS['__deprecations'] = [];
            $entry = ['key' => $rel . '#' . $name, 'name' => (string) $name, 'code' => $code];
            try {
                $twig = parse_environment('fixtures');
                $module = $twig->parse($twig->tokenize(new Source($code, (string) $name)));
                $out = '';
                parse_dump_node($module, 0, $out);
                $entry += ['dump' => $out, 'deprecations' => $GLOBALS['__deprecations']];
            } catch (\Throwable $e) {
                $entry += ['error' => get_class($e) . ': ' . $e->getMessage(), 'deprecations' => $GLOBALS['__deprecations']];
            }
            $results[] = $entry;
        }
    }
    echo json_encode(['results' => $results], JSON_INVALID_UTF8_SUBSTITUTE);
}
