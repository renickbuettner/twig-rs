<?php
// Renders / benchmarks the complex-layout example with PHP Twig (vendor/twig mounted at /twig).
// Usage: php php-render.php render|bench <templates-dir> <data.json> [mode] [iters] [warmup] [entry]
// Modes: cold (new Environment; with TWIG_CACHE_DIR set, a populated disk cache), warm, warm-load.
// Timing uses hrtime inside the process; file reading and json_decode happen before the clock starts.
require '/twig/vendor-autoload.php';

use Twig\Environment;
use Twig\Loader\ArrayLoader;

[$_, $cmd, $tplDir, $dataFile] = $argv;
$mode = $argv[5] ?? 'warm';
$iters = (int)($argv[6] ?? 30);
$warmup = (int)($argv[7] ?? 5);
$entry = $argv[8] ?? 'pages/articles.twig';
$cache = getenv('TWIG_CACHE_DIR') ?: false;

$templates = [];
$it = new RecursiveIteratorIterator(new RecursiveDirectoryIterator($tplDir, FilesystemIterator::SKIP_DOTS));
foreach ($it as $f) {
    if ($f->getExtension() === 'twig') {
        $templates[str_replace('\\', '/', substr($f->getPathname(), strlen(rtrim($tplDir, '/')) + 1))] = file_get_contents($f->getPathname());
    }
}
ksort($templates);
$ctx = json_decode(file_get_contents($dataFile), true, 512, JSON_THROW_ON_ERROR);

function newEnv(array $templates, $cache): Environment {
    return new Environment(new ArrayLoader($templates), ['cache' => $cache, 'auto_reload' => false]);
}

if ($cmd === 'render') {
    fwrite(STDOUT, newEnv($templates, false)->render($entry, $ctx));
    exit(0);
}

// Prime Twig's own classes (lexer, parser, compiler, extensions) with a trivial template so that
// "cold" measures template compilation, not autoloading of the engine.
(new Environment(new ArrayLoader(['__prime' => '{% extends "__p2" %}{% block a %}{{ x|upper }}{% endblock %}', '__p2' => '{% block a %}{% endblock %}']), ['cache' => false]))->render('__prime', ['x' => 'y']);

if ($cache !== false && $mode === 'cold') {
    // populate the disk cache once (not timed); cold then measures load-from-cache + render
    newEnv($templates, $cache)->render($entry, $ctx);
}

$samples = [];
$bytes = 0;
$total = $warmup + $iters;
$env = null;
$tpl = null;
if ($mode === 'warm' || $mode === 'warm-load') {
    $env = newEnv($templates, $cache);
    $tpl = $env->load($entry);
}
for ($i = 0; $i < $total; $i++) {
    $t = hrtime(true);
    if ($mode === 'cold') {
        $out = newEnv($templates, $cache)->render($entry, $ctx);
    } elseif ($mode === 'warm') {
        $out = $tpl->render($ctx);
    } else {
        $out = $env->render($entry, $ctx);
    }
    $ns = hrtime(true) - $t;
    $bytes = strlen($out);
    if ($i >= $warmup) $samples[] = $ns;
}
$s = $samples;
sort($s);
$n = count($s);
$pct = fn(float $p) => $s[max(1, (int)ceil($p / 100 * $n)) - 1];
echo json_encode([
    'runtime' => 'php', 'mode' => $mode, 'output_bytes' => $bytes, 'n' => $n,
    'min_ns' => $s[0], 'median_ns' => $pct(50), 'p95_ns' => $pct(95),
    'mean_ns' => intdiv(array_sum($s), $n), 'samples_ns' => $samples,
]), "\n";
