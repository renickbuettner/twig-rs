<?php
// Renders / benchmarks the complex-layout example with PHP Twig (vendor/twig mounted at /twig).
// Usage: php php-render.php render|bench <templates-dir> <data.json> [mode] [iters] [warmup] [entry]
// Modes:
//   cold       one fresh PHP process per sample (Twig compiles the templates, or with TWIG_CACHE_DIR set
//              loads the already compiled classes from that directory); the timed span is
//              new Environment + render, after Twig's own classes were primed (see below).
//   warm       Environment and template already loaded, `$tpl->render()` only.
//   warm-load  `$env->render($name)` per iteration (template lookup in the environment's class cache).
// cold-child and populate are internal modes used by `cold`.
// Timing uses hrtime inside the process; file reading and json_decode happen before the clock starts.
require '/twig/vendor-autoload.php';

use Twig\Environment;
use Twig\Loader\ArrayLoader;

[$_, $cmd, $tplDir, $dataFile] = $argv;
$mode = $argv[4] ?? 'warm';
$iters = (int)($argv[5] ?? 30);
$warmup = (int)($argv[6] ?? 5);
$entry = $argv[7] ?? 'pages/articles.twig';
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

function emit(string $mode, int $bytes, array $samples): void {
    $s = $samples;
    sort($s);
    $n = count($s);
    $pct = fn(float $p) => $s[max(1, (int)ceil($p / 100 * $n)) - 1];
    echo json_encode([
        'runtime' => 'php', 'mode' => $mode, 'output_bytes' => $bytes, 'n' => $n,
        'min_ns' => $s[0], 'median_ns' => $pct(50), 'p95_ns' => $pct(95),
        'mean_ns' => intdiv(array_sum($s), $n), 'samples_ns' => $samples,
    ]), "\n";
}

if ($cmd === 'render') {
    fwrite(STDOUT, newEnv($templates, false)->render($entry, $ctx));
    exit(0);
}

if ($cmd === 'bench' && $mode === 'cold') {
    // Parent: spawn fresh processes. The php ini flags are forwarded through PHP_FLAGS_INNER.
    $flags = getenv('PHP_FLAGS_INNER') ?: '';
    $base = escapeshellarg(PHP_BINARY) . " $flags " . escapeshellarg(__FILE__);
    $args = escapeshellarg($tplDir) . ' ' . escapeshellarg($dataFile);
    if ($cache !== false) {
        // populate the disk cache in a separate process (untimed)
        exec("$base populate $args warm 1 0 " . escapeshellarg($entry) . ' 2>&1', $o, $rc);
        if ($rc !== 0) { fwrite(STDERR, implode("\n", $o)); exit(1); }
    }
    $samples = [];
    $bytes = 0;
    for ($i = 0; $i < $warmup + $iters; $i++) {
        $o = [];
        exec("$base cold-child $args cold 1 0 " . escapeshellarg($entry) . ' 2>&1', $o, $rc);
        $r = json_decode($o[count($o) - 1] ?? '', true);
        if ($rc !== 0 || !$r) { fwrite(STDERR, implode("\n", $o)); exit(1); }
        $bytes = $r['bytes'];
        if ($i >= $warmup) $samples[] = $r['ns'];
    }
    emit('cold', $bytes, $samples);
    exit(0);
}
if ($cmd === 'populate') {
    newEnv($templates, $cache)->render($entry, $ctx);
    exit(0);
}

// Prime Twig's own classes (lexer, parser, compiler, node classes, extensions) so that "cold" measures
// compiling/loading the example's templates and not PHP autoloading the engine. The prime templates carry a
// trailing comment, which changes ArrayLoader's cache key and therefore the generated class names.
$prime = array_map(fn($t) => $t . '{# prime #}', $templates);
newEnv($prime, false)->render($entry, $ctx);

if ($cmd === 'cold-child') {
    $t = hrtime(true);
    $out = newEnv($templates, $cache)->render($entry, $ctx);
    echo json_encode(['ns' => hrtime(true) - $t, 'bytes' => strlen($out)]), "\n";
    exit(0);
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
emit($mode, $bytes, $samples);
