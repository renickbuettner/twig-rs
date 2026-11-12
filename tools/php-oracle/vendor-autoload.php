<?php
// Minimal PSR-4 autoloader for the Twig submodule (no composer needed).
spl_autoload_register(function (string $class): void {
    if (str_starts_with($class, 'Twig\\')) {
        $file = '/twig/src/' . str_replace('\\', '/', substr($class, 5)) . '.php';
        if (is_file($file)) require $file;
    }
});
require '/twig/src/Resources/core.php';
require '/twig/src/Resources/debug.php';
require '/twig/src/Resources/escaper.php';
require '/twig/src/Resources/string_loader.php';
