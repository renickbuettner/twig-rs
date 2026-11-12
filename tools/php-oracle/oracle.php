<?php
// Renders templates with the reference Twig implementation.
// Input (stdin JSON): {"templates": {"name": "source"}, "template": "name", "data": {...}, "config": {...}}
// Output (stdout JSON): {"output": "..."} or {"error": "Class: message"}
require '/twig/vendor-autoload.php';

$in = json_decode(stream_get_contents(STDIN), true);
$twig = new \Twig\Environment(new \Twig\Loader\ArrayLoader($in['templates']), $in['config'] ?? []);
try {
    echo json_encode(['output' => $twig->render($in['template'] ?? 'index.twig', $in['data'] ?? [])]);
} catch (\Throwable $e) {
    echo json_encode(['error' => get_class($e) . ': ' . $e->getMessage()]);
}
