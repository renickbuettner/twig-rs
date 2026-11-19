<?php
// Evaluates one fixture's --DATA-- code like IntegrationTestCase does and exports the result as
// typed JSON (see conformance/golden/data/README.md). Input: {"mode":"data","code":"..."}.
// Objects are exported structurally (class, parents, public properties, iteration, count, string
// value, zero-argument getters); anything that cannot be expressed fails the export.

final class ExportFailure extends \RuntimeException {}

final class TwigRecorder
{
    public array $calls = [];

    public function getExtension(string $class): object
    {
        $rec = $this;

        return new class($rec, $class) {
            public function __construct(private TwigRecorder $rec, private string $class) {}

            public function __call(string $name, array $args)
            {
                $this->rec->calls[] = ['extension' => $this->class, 'method' => $name, 'args' => array_map('export_value', $args)];
            }
        };
    }

    public function __call(string $name, array $args)
    {
        throw new ExportFailure('$twig->'.$name.'() needs a template instance');
    }
}

function export_value(mixed $v, int $depth = 0): mixed
{
    if ($depth > 8) {
        throw new ExportFailure('nesting too deep or circular');
    }
    if (null === $v || \is_bool($v) || \is_int($v)) {
        return $v;
    }
    if (\is_float($v)) {
        return ['$float' => is_nan($v) ? 'NAN' : (is_infinite($v) ? ($v > 0 ? 'INF' : '-INF') : var_export($v, true))];
    }
    if (\is_string($v)) {
        return preg_match('//u', $v) ? $v : ['$bytes' => base64_encode($v)];
    }
    if (\is_array($v)) {
        $out = [];
        foreach ($v as $k => $x) {
            $out[] = [$k, export_value($x, $depth + 1)];
        }

        return ['$array' => $out];
    }
    if ($v instanceof \DateTimeInterface) {
        return ['$object' => $v instanceof \DateTimeImmutable ? 'DateTimeImmutable' : 'DateTime', 'timestamp' => (int) $v->format('U'), 'micro' => (int) $v->format('u'), 'timezone' => $v->getTimezone()->getName()];
    }
    if ($v instanceof \DateTimeZone) {
        return ['$object' => 'DateTimeZone', 'name' => $v->getName()];
    }
    if ($v instanceof \DateInterval) {
        return ['$object' => 'DateInterval', 'y' => $v->y, 'm' => $v->m, 'd' => $v->d, 'h' => $v->h, 'i' => $v->i, 's' => $v->s, 'micro' => (int) round($v->f * 1000000), 'invert' => $v->invert, 'days' => $v->days];
    }
    if ($v instanceof \Twig\Markup) {
        $r = new \ReflectionProperty($v, 'safeStrategies');

        return ['$object' => 'Twig\\Markup', 'content' => (string) $v, 'strategies' => $r->getValue($v)];
    }
    if ($v instanceof \Closure || $v instanceof \Generator) {
        throw new ExportFailure('closures and generators cannot be exported');
    }
    foreach (['__call', '__get', '__isset', '__callStatic'] as $magic) {
        if (method_exists($v, $magic)) {
            throw new ExportFailure($v::class.' defines '.$magic.'() which cannot be exported');
        }
    }
    $o = ['$object' => $v::class, 'parents' => array_values(class_parents($v) + class_implements($v)), 'props' => []];
    $rc = new \ReflectionObject($v);
    foreach ($rc->getProperties(\ReflectionProperty::IS_PUBLIC) as $p) {
        if ($p->isInitialized($v) && !$p->isStatic()) {
            $o['props'][$p->getName()] = export_value($p->getValue($v), $depth + 1);
        }
    }
    if ($v instanceof \Traversable && !$v instanceof \SplObjectStorage) {
        $o['items'] = [];
        foreach ($v as $k => $x) {
            $o['items'][] = [export_value($k, $depth + 1), export_value($x, $depth + 1)];
        }
    }
    if ($v instanceof \SplObjectStorage) {
        throw new ExportFailure('SplObjectStorage cannot be exported');
    }
    if ($v instanceof \Countable) {
        $o['count'] = \count($v);
    }
    if ($v instanceof \Stringable) {
        $o['string'] = (string) $v;
    }
    $getters = [];
    foreach ($rc->getMethods(\ReflectionMethod::IS_PUBLIC) as $m) {
        $n = $m->getName();
        if (!$m->isStatic() && !$m->isConstructor() && 0 === $m->getNumberOfRequiredParameters() && 0 === $m->getNumberOfParameters() && preg_match('/^(get|is|has)[A-Z]/', $n) && !str_starts_with($n, '__')) {
            if ($m->getDeclaringClass()->isInternal()) {
                continue;
            }
            $getters[$n] = export_value($m->invoke($v), $depth + 1);
        }
    }
    if ($getters) {
        $o['getters'] = $getters;
    }

    return $o;
}

function run_data(array $in): void
{
    date_default_timezone_set('UTC');
    $twig = new TwigRecorder();
    try {
        $value = (static function (string $code, $twig) {
            return eval($code.';');
        })($in['code'], $twig);
        echo json_encode(['value' => export_value($value), 'default_timezone' => date_default_timezone_get(), 'calls' => $twig->calls], JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_PRESERVE_ZERO_FRACTION);
    } catch (\Throwable $e) {
        echo json_encode(['unsupported' => $e::class.': '.$e->getMessage()]);
    }
}
