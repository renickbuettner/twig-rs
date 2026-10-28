<?php
// Renders templates with the reference Twig implementation.
// Input (stdin JSON): {"templates": {"name": "source"}, "template": "name", "data": {...}, "config": {...}}
// Output (stdout JSON): {"output": "..."} or {"error": "Class: message"}
require '/twig/vendor-autoload.php';

// symfony/deprecation-contracts replacement: collects deprecations ("lex" mode reports them).
$GLOBALS['__deprecations'] = [];
function trigger_deprecation(string $package, string $version, string $message, mixed ...$args): void
{
    $GLOBALS['__deprecations'][] = 'Since ' . $package . ' ' . $version . ': ' . ($args ? \sprintf($message, ...$args) : $message);
}

$in = json_decode(stream_get_contents(STDIN), true);

// Mode "parse": parse templates and dump the AST (see parse.php).
if (($in['mode'] ?? '') === 'parse') {
    require '/parse.php';
    isset($in['fixtures_dir']) ? run_parse_fixtures($in['fixtures_dir']) : run_parse($in);
    exit;
}
if (($in['mode'] ?? '') === 'data') {
    require '/data_export.php';
    run_data($in);
    exit;
}
if (($in['mode'] ?? '') === 'semantics') {
    require '/semantics.php';
    run_semantics($in);
    exit;
}
if (($in['mode'] ?? '') === 'ext') {
    require '/ext.php';
    run_ext($in);
    exit;
}
// Mode "render": {"mode":"render","cases":[{"templates":{...},"template":"index.twig","data":{...},"config":{...}}]}
// Output: {"php":"...","twig":"...","results":[{"output":"..."}|{"error":"Class: message"}, ...]}
if (($in['mode'] ?? '') === 'render') {
    $results = [];
    foreach ($in['cases'] as $case) {
        $env = new \Twig\Environment(new \Twig\Loader\ArrayLoader($case['templates']), array_merge(['cache' => false, 'strict_variables' => true], $case['config'] ?? []));
        date_default_timezone_set('UTC');
        foreach (($case['setup'] ?? []) as $setup => $arg) {
            // Environment setup JSON cannot express: see render_cases_m5.py.
            switch ($setup) {
                case 'timezone': $env->getExtension(\Twig\Extension\CoreExtension::class)->setTimezone($arg); break;
                case 'date_format': $env->getExtension(\Twig\Extension\CoreExtension::class)->setDateFormat($arg[0], $arg[1]); break;
                case 'number_format': $env->getExtension(\Twig\Extension\CoreExtension::class)->setNumberFormat($arg[0], $arg[1], $arg[2]); break;
                case 'escaper_rot13': $env->getRuntime(\Twig\Runtime\EscaperRuntime::class)->setEscaper('rot13', fn ($s) => str_rot13($s)); break;
                case 'escaper_charset': $env->getRuntime(\Twig\Runtime\EscaperRuntime::class)->setEscaper('charset', fn ($s, $c) => $c . ':' . $s); break;
                case 'default_timezone': date_default_timezone_set($arg); break;
                case 'mt_seed': mt_srand($arg); break;
                default: throw new \LogicException("unknown setup $setup");
            }
        }
        $GLOBALS['__deprecations'] = [];
        try {
            $results[] = ['output' => $env->render($case['template'] ?? 'index.twig', $case['data'] ?? [])];
        } catch (\Throwable $e) {
            $results[] = ['error' => get_class($e) . ': ' . $e->getMessage()];
        }
    }
    echo json_encode(['php' => PHP_VERSION, 'twig' => \Twig\Environment::VERSION, 'results' => $results], JSON_INVALID_UTF8_SUBSTITUTE);
    exit;
}
$twig = new \Twig\Environment(new \Twig\Loader\ArrayLoader($in['templates'] ?? []), $in['config'] ?? []);

// Mode "lex": {"mode":"lex","code":"...","options":{...}} dumps the token stream produced by Twig's Lexer.
// Output (single case): {"tokens":[{"type":"NAME_TYPE","value":"x","line":1,"column":4,"doc":null}, ...]} or {"error": "...", "raw": "...", "line": n, "column": n|null}
// Mode "operators": dumps the lexer operator regex.
if (($in['mode'] ?? '') === 'operators') {
    $lexer = new \Twig\Lexer($twig);
    $m = new \ReflectionMethod($lexer, 'getOperatorRegex');
    echo json_encode(['regex' => $m->invoke($lexer)]);
    exit;
}
if (($in['mode'] ?? '') === 'lex') {
    // "cases" is a list of {"code": ..., "options": {...}}; a single case may also be given as top-level "code".
    $cases = $in['cases'] ?? [['code' => $in['code'], 'options' => $in['options'] ?? []]];
    $results = [];
    foreach ($cases as $case) {
        $src = new \Twig\Source($case['code'], 'index.twig');
        $GLOBALS['__deprecations'] = [];
        try {
            $options = $case['options'] ?? [];
            $lexer = new \Twig\Lexer($twig, $options);
            if (isset($case['operators'])) {
                foreach ($case['operators'] as $name) {
                    $twig->getExpressionParsers()->add([new \Twig\ExpressionParser\Prefix\UnaryOperatorExpressionParser(\Twig\Node\Expression\Unary\NotUnary::class, $name, 50)]);
                }
                $lexer = new \Twig\Lexer($twig, $options);
            }
            $stream = $lexer->tokenize($src);
            $out = [];
            while (true) {
                $t = $stream->getCurrent();
                $r = new \ReflectionProperty($t, 'type');
                $type = \Twig\Token::typeToString($r->getValue($t), true);
                $v = $t->getValue();
                $out[] = ['type' => $type, 'value' => is_string($v) ? $v : (is_int($v) ? ['int' => $v] : ['float' => (string) $v]), 'line' => $t->getLine(), 'column' => $src->getColumn($t->getOffset() ?? -1), 'doc' => $t->getDocumentation()];
                if ($stream->isEOF()) break;
                $stream->next();
            }
            $results[] = ['tokens' => $out, 'deprecations' => $GLOBALS['__deprecations']];
        } catch (\Twig\Error\Error $e) {
            $results[] = ['error' => $e->getMessage(), 'raw' => $e->getRawMessage(), 'line' => $e->getTemplateLine(), 'column' => $e->getTemplateColumn()];
        }
    }
    echo json_encode(isset($in['cases']) ? ['results' => $results] : $results[0], JSON_INVALID_UTF8_SUBSTITUTE);
    exit;
}
try {
    echo json_encode(['output' => $twig->render($in['template'] ?? 'index.twig', $in['data'] ?? [])]);
} catch (\Throwable $e) {
    echo json_encode(['error' => get_class($e) . ': ' . $e->getMessage()]);
}
