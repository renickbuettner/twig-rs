<?php

/*
 * Records what PHP Twig parses templates to (AST dump or error) and which deprecations that
 * triggers, for the parser differential tests. The dump format is documented in
 * crates/twig/src/ast/dump.rs.
 *
 * `fixtures` writes conformance/golden/parse-fixtures.golden: every template of every upstream
 * `.test` fixture, parsed in the environment of Twig's own `IntegrationTest`.
 *
 * `cases` re-records crates/twig-conformance/tests/golden/parse.golden: it reads the `CASE` and
 * `PROFILE` lines of that file (add a case by adding those two lines) and writes new outcomes.
 *
 * Usage, from the repository root:
 *   php() { podman run --rm -i -v "$PWD:/repo:ro" -w /repo docker.io/library/php:8.5-cli php "$@"; }
 *   php tools/php-oracle/parse.php fixtures > conformance/golden/parse-fixtures.golden
 *   php tools/php-oracle/parse.php cases > parse.golden.new &&
 *     mv parse.golden.new crates/twig-conformance/tests/golden/parse.golden
 */

declare(strict_types=1);

namespace PHPUnit\Framework {
    // `IntegrationTest` only contributes its extensions and callbacks; PHPUnit is not needed.
    abstract class TestCase
    {
    }
}

namespace {
    use Twig\Environment;
    use Twig\ExtensionSet;
    use Twig\Loader\ArrayLoader;
    use Twig\Node\Node;
    use Twig\NodeVisitor\EscaperNodeVisitor;
    use Twig\NodeVisitor\OptimizerNodeVisitor;
    use Twig\NodeVisitor\SandboxNodeVisitor;
    use Twig\Source;
    use Twig\Test\IntegrationTestCase;
    use Twig\Tests\IntegrationTest;
    use Twig\TwigFilter;
    use Twig\TwigFunction;
    use Twig\TwigTest;

    error_reporting(\E_ALL);
    ini_set('display_errors', 'stderr');

    $mode = $argv[1] ?? '';
    if (!in_array($mode, ['fixtures', 'cases'], true)) {
        fwrite(\STDERR, "usage: parse.php fixtures|cases [twig-directory]\n");
        exit(2);
    }
    $root = dirname(__DIR__, 2);
    $twig = $argv[2] ?? "$root/vendor/twig";

    // `symfony/deprecation-contracts`
    function trigger_deprecation(string $package, string $version, string $message, mixed ...$args): void
    {
        @trigger_error(($package || $version ? "Since $package $version: " : '').($args ? vsprintf($message, $args) : $message), \E_USER_DEPRECATED);
    }

    spl_autoload_register(static function (string $class) use ($twig): void {
        foreach (['Twig\\Tests\\' => '/tests/', 'Twig\\' => '/src/'] as $prefix => $directory) {
            if (str_starts_with($class, $prefix)) {
                $file = $twig.$directory.str_replace('\\', '/', substr($class, strlen($prefix))).'.php';
                if (is_file($file)) {
                    require $file;

                    return;
                }
            }
        }
    });
    foreach (['core', 'debug', 'escaper', 'string_loader'] as $resource) {
        require "$twig/src/Resources/$resource.php";
    }
    require "$twig/tests/IntegrationTest.php";

    function json(string $value, int $flags = \JSON_UNESCAPED_UNICODE): string
    {
        return json_encode($value, $flags | \JSON_UNESCAPED_SLASHES | \JSON_INVALID_UTF8_SUBSTITUTE | \JSON_THROW_ON_ERROR);
    }

    function scalar(mixed $value): string
    {
        return match (true) {
            null === $value => 'null',
            is_bool($value) => $value ? 'true' : 'false',
            is_int($value) => (string) $value,
            is_float($value) => sprintf('float(0x%016x)', unpack('J', pack('E', $value))[1]),
            is_string($value) => json($value),
            is_array($value) && array_is_list($value) => '['.implode(', ', array_map('scalar', $value)).']',
            is_array($value) => '{'.implode(', ', array_map(static fn ($k, $v) => json((string) $k).': '.scalar($v), array_keys($value), $value)).'}',
            $value instanceof TwigFilter => 'filter('.json($value->getName()).')',
            $value instanceof TwigFunction => 'function('.json($value->getName()).')',
            $value instanceof TwigTest => 'test('.json($value->getName()).')',
            default => throw new LogicException('Unsupported attribute value: '.get_debug_type($value)),
        };
    }

    function dump(Node $node, int $level, array &$lines): void
    {
        $indent = str_repeat('  ', $level);
        $class = $node::class;
        $line = $indent.substr($class, strrpos($class, '\\') + 1).' line='.$node->getTemplateLine();
        if (null !== $node->getNodeTag() && '' !== $node->getNodeTag()) {
            $line .= ' tag='.$node->getNodeTag();
        }
        if (null !== $node->getDocumentation()) {
            $line .= ' doc='.json($node->getDocumentation());
        }
        $lines[] = $line;

        $attributes = (function () { return $this->attributes; })->bindTo($node, Node::class)();
        ksort($attributes, \SORT_STRING);
        foreach ($attributes as $name => $value) {
            if (str_starts_with((string) $name, '_')) {
                continue;
            }
            if ($value instanceof Node) {
                $lines[] = "$indent  attr $name =";
                dump($value, $level + 2, $lines);
            } else {
                $lines[] = "$indent  attr $name = ".scalar($value);
            }
        }
        foreach ($node as $key => $child) {
            $lines[] = "$indent  node $key =";
            dump($child, $level + 2, $lines);
        }
    }

    $hook = static fn (string $method) => (new ReflectionMethod(IntegrationTest::class, $method))->invoke(
        (new ReflectionClass(IntegrationTest::class))->newInstanceWithoutConstructor()
    );
    $parseTemplates = new ReflectionMethod(IntegrationTestCase::class, 'parseTemplates');

    // `default`: a plain environment, as `twig_rs::Environment::new()`
    $environment = static function (array $templates, string $profile = 'fixtures') use ($hook): Environment {
        if ('default' === $profile) {
            $env = new Environment(new ArrayLoader($templates), ['cache' => false]);
        } else {
            $env = new Environment(new ArrayLoader($templates), ['cache' => false, 'strict_variables' => true, 'autoescape' => false]);
            $env->addGlobal('global', 'global');
            foreach ($hook('getRuntimeLoaders') as $loader) {
                $env->addRuntimeLoader($loader);
            }
            foreach ($hook('getExtensions') as $extension) {
                $env->addExtension($extension);
            }
            foreach (['Filter', 'Function', 'Test'] as $kind) {
                foreach ($hook("getUndefined{$kind}Callbacks") as $callback) {
                    $env->{"registerUndefined{$kind}Callback"}($callback);
                }
            }
        }

        // twig-rs's parser output carries no `Check*` nodes (the sandbox policy is checked while
        // rendering), no `escape` filters (a later compile pass inserts them) and none of the
        // optimizer's rewrites.
        $env->getNodeVisitors();
        $set = (new ReflectionProperty(Environment::class, 'extensionSet'))->getValue($env);
        $visitors = new ReflectionProperty(ExtensionSet::class, 'visitors');
        $visitors->setValue($set, array_values(array_filter(
            $visitors->getValue($set),
            static fn (object $visitor): bool => !$visitor instanceof SandboxNodeVisitor
                && !$visitor instanceof EscaperNodeVisitor
                && !$visitor instanceof OptimizerNodeVisitor,
        )));

        return $env;
    };

    $record = static function (Environment $env, string $case, string $profile, string $code, string $template, bool $withSource): void {
        // the record lines of the `cases` golden are pure ASCII, its dumps are not
        $unicode = $withSource ? \JSON_UNESCAPED_UNICODE : 0;
        $deprecations = [];
        set_error_handler(static function (int $type, string $message) use (&$deprecations): bool {
            $deprecations[] = $message;

            return true;
        }, \E_USER_DEPRECATED);
        $lines = [];
        try {
            dump($env->parse($env->tokenize(new Source($code, $template))), 0, $lines);
            $error = null;
        } catch (Throwable $e) {
            $error = $e::class.': '.$e->getMessage();
        } finally {
            restore_error_handler();
        }

        echo 'CASE '.json($case, $unicode)."\nPROFILE $profile\n";
        if ($withSource) {
            echo 'SOURCE '.json($code, $unicode)."\n";
        }
        foreach ($deprecations as $deprecation) {
            echo 'DEPRECATION '.json($deprecation, $unicode)."\n";
        }
        echo null === $error ? "DUMP\n| ".implode("\n| ", $lines)."\nEND\n" : 'ERROR '.json($error, $unicode)."\n";
    };

    $header = '# php: '.\PHP_VERSION."\n# twig: ".Environment::VERSION."\n";

    if ('cases' === $mode) {
        $golden = file_get_contents("$root/crates/twig-conformance/tests/golden/parse.golden");
        preg_match_all('/^CASE (.*)\nPROFILE (\w+)$/m', $golden, $cases, \PREG_SET_ORDER);
        echo $header;
        foreach ($cases as [, $case, $profile]) {
            $code = json_decode($case, false, 512, \JSON_THROW_ON_ERROR);
            $record($environment(['index.twig' => $code], $profile), $code, $profile, $code, 'index.twig', false);
        }
        exit;
    }

    $fixtures = "$twig/tests/Fixtures/";
    $files = [];
    foreach (new RecursiveIteratorIterator(new RecursiveDirectoryIterator($fixtures)) as $file) {
        if (str_ends_with((string) $file, '.test')) {
            $files[] = substr((string) $file, strlen($fixtures));
        }
    }
    sort($files, \SORT_STRING);

    echo $header;
    foreach ($files as $name) {
        $test = file_get_contents($fixtures.$name);
        // the two patterns of `IntegrationTestCase`: only the first one trims the last template
        if (!preg_match('/--TEST--.*?((?:--TEMPLATE(?:\(.*?\))?--(?:.*?))+)\s*(?:--DATA--\s*.*)?\s*--EXCEPTION--/s', $test, $match)
            && !preg_match('/--TEST--.*?((?:--TEMPLATE(?:\(.*?\))?--(?:.*?))+)--DATA--.*?--EXPECT--/s', $test, $match)
        ) {
            throw new RuntimeException("Invalid fixture $name");
        }
        $templates = $parseTemplates->invoke(null, $match[1]);
        $env = $environment($templates);
        foreach ($templates as $template => $code) {
            $record($env, "$name#$template", 'fixtures', $code, $template, true);
        }
    }
}
