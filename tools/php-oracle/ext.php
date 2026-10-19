<?php
// Mode "ext": renders with sandbox policies, host objects and collected deprecations.
// Case: {"templates":{...},"template":"index.twig","data":{...},"config":{...},
//        "sandbox":{"tags":[],"filters":[],"methods":{},"properties":{},"functions":[],"tests":[],
//                   "strict":false,"global":false}, "globals":{...}}
// Data values {"__obj__":"FooObject"} become host objects (see below).
// Result: {"output": ...}|{"error": "Class: message"} plus "deprecations": [...]

class FooObject
{
    public $foo = 'foo';
    public $bar = 'bar';

    public function foo() { return 'foo'; }
    public function bar() { return 'bar'; }
    public function getFooBar() { return 'foobar'; }
    public function getBar() { return 'getbar'; }
    public function __toString() { return 'ObjectAsString'; }
}

class PlainObject
{
    public $name = 'plain';

    public function name() { return 'plain'; }
}

function ext_convert($v)
{
    if (is_array($v)) {
        if (isset($v['__obj__']) && 1 === count($v)) {
            return new $v['__obj__']();
        }
        return array_map('ext_convert', $v);
    }
    return $v;
}

function run_ext(array $in): void
{
    $results = [];
    foreach ($in['cases'] as $case) {
        $env = new \Twig\Environment(new \Twig\Loader\ArrayLoader($case['templates']), array_merge(['cache' => false, 'strict_variables' => true], $case['config'] ?? []));
        if (isset($case['sandbox'])) {
            $s = $case['sandbox'];
            $policy = new \Twig\Sandbox\SecurityPolicy($s['tags'] ?? [], $s['filters'] ?? [], $s['methods'] ?? [], $s['properties'] ?? [], $s['functions'] ?? [], $s['tests'] ?? []);
            $policy->setStrict($s['strict'] ?? false);
            $env->addExtension(new \Twig\Extension\SandboxExtension($policy, $s['global'] ?? false));
        }
        foreach ($case['globals'] ?? [] as $k => $v) {
            $env->addGlobal($k, ext_convert($v));
        }
        $GLOBALS['__deprecations'] = [];
        try {
            $r = ['output' => $env->render($case['template'] ?? 'index.twig', ext_convert($case['data'] ?? []))];
        } catch (\Throwable $e) {
            $r = ['error' => get_class($e) . ': ' . $e->getMessage()];
        }
        $r['deprecations'] = $GLOBALS['__deprecations'];
        $results[] = $r;
    }
    echo json_encode(['php' => PHP_VERSION, 'twig' => \Twig\Environment::VERSION, 'results' => $results], JSON_INVALID_UTF8_SUBSTITUTE);
}
