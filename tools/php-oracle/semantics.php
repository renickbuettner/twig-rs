<?php
// Mode "semantics": renders operator templates over a pool of typed values.
// Input: {"mode":"semantics","pool":[typed...],"ops":[{"name":"+","tpl":"{{ (a + b)|repr }}","arity":2}, ...]}
// Typed values: ["null"], ["bool",true], ["int","123"], ["float","1.5"|"INF"|"-INF"|"NAN"|"-0.0"], ["str","x"], ["arr",[[key,typed],...]]
// Output: {"php":..,"twig":..,"precision":..,"serialize_precision":..,"pool":[repr...],"cases":[[op,i,j,result],...]}

function php_repr($v): string
{
    if (null === $v) return 'null';
    if (is_bool($v)) return $v ? 'true' : 'false';
    if (is_int($v)) return 'i:'.$v;
    if (is_float($v)) return 'f:'.var_export($v, true);
    if (is_string($v)) return 's:'.json_encode($v, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_INVALID_UTF8_SUBSTITUTE);
    if (is_array($v)) {
        $parts = [];
        foreach ($v as $k => $x) {
            $parts[] = (is_int($k) ? 'i:'.$k : 's:'.json_encode($k, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES)).'=>'.php_repr($x);
        }
        return '['.implode(',', $parts).']';
    }
    return 'o:'.get_class($v);
}

function php_typed($t)
{
    switch ($t[0]) {
        case 'null': return null;
        case 'bool': return (bool) $t[1];
        case 'int': return (int) $t[1];
        case 'float':
            return match ($t[1]) { 'INF' => INF, '-INF' => -INF, 'NAN' => NAN, '-0.0' => -0.0, default => (float) $t[1] };
        case 'str': return $t[1];
        case 'arr':
            $out = [];
            foreach ($t[1] as [$k, $x]) { $out[$k] = php_typed($x); }
            return $out;
    }
    throw new \InvalidArgumentException('bad typed value');
}

function run_semantics(array $in): void
{
    set_error_handler(static fn () => true);
    $pool = array_map('php_typed', $in['pool']);
    $reprs = array_map('php_repr', $pool);
    $cases = [];
    foreach ($in['ops'] as $oi => $op) {
        $twig = new \Twig\Environment(new \Twig\Loader\ArrayLoader(['t' => $op['tpl']]), ['autoescape' => false, 'strict_variables' => true, 'cache' => false]);
        $twig->addFilter(new \Twig\TwigFilter('repr', 'php_repr'));
        $tpl = $twig->load('t');
        $n = count($pool);
        for ($i = 0; $i < $n; $i++) {
            for ($j = 0; $j < ($op['arity'] === 2 ? $n : 1); $j++) {
                try {
                    $res = $tpl->render(['a' => $pool[$i], 'b' => $pool[$j]]);
                } catch (\Throwable $e) {
                    $p = $e->getPrevious() ?? $e;
                    $res = '!'.get_class($p).': '.($e instanceof \Twig\Error\Error && !$e->getPrevious() ? $e->getRawMessage() : $p->getMessage());
                }
                $cases[] = [$op['name'], $i, $op['arity'] === 2 ? $j : -1, $res];
            }
        }
    }
    echo json_encode(['php' => PHP_VERSION, 'twig' => \Twig\Environment::VERSION, 'precision' => ini_get('precision'), 'serialize_precision' => ini_get('serialize_precision'), 'pool' => $reprs, 'cases' => $cases], JSON_UNESCAPED_UNICODE | JSON_INVALID_UTF8_SUBSTITUTE);
}
