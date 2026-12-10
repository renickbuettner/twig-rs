<?php
// Reads tab-separated requests on stdin and answers one line each on stdout.
//
//   slug   <locale> <separator> <text>   AsciiSlugger::slug, as twig/string-extra calls it
//   icu    <id>     <text>               Transliterator::create(id)->transliterate(text)
//   iconv  <text>                        the last step of UnicodeString::ascii, per character
//   ascii  <locale> <text>               the string before the separator is put in
//
// Text fields are JSON strings without the quotes, so tabs and line breaks survive.
// `php oracle.php versions` prints what answered.

require __DIR__.'/vendor/autoload.php';

use Symfony\Component\String\Slugger\AsciiSlugger;
use Symfony\Component\String\UnicodeString;

function versions(): string
{
    $installed = json_decode(file_get_contents(__DIR__.'/vendor/composer/installed.json'), true);
    $packages = [];
    foreach ($installed['packages'] as $package) {
        if (in_array($package['name'], ['symfony/string', 'twig/string-extra', 'twig/twig'], true)) {
            $packages[] = $package['name'].' '.ltrim($package['version'], 'v');
        }
    }
    sort($packages);

    return 'PHP '.PHP_VERSION.', ICU '.INTL_ICU_VERSION.', Unicode '.IntlChar::getUnicodeVersion()[0].'.'.IntlChar::getUnicodeVersion()[1]
        .', iconv '.ICONV_IMPL.' '.ICONV_VERSION.', '.implode(', ', $packages);
}

function text(string $field): string
{
    return json_decode('"'.$field.'"', false, 2, JSON_THROW_ON_ERROR);
}

function out(string $value): void
{
    echo substr(json_encode($value, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR), 1, -1), "\n";
}

if (($argv[1] ?? '') === 'versions') {
    echo versions(), "\n";
    exit(0);
}

$slugger = new AsciiSlugger();
$transliterators = [];
setlocale(LC_CTYPE, 'C');
while (false !== $line = fgets(STDIN)) {
    $fields = explode("\t", rtrim($line, "\n"));
    switch ($fields[0]) {
        case 'slug':
            out((string) $slugger->slug(text($fields[3]), text($fields[2]), '' === $fields[1] ? null : $fields[1]));
            break;
        case 'icu':
            $t = $transliterators[$fields[1]] ??= Transliterator::create($fields[1]);
            out(null === $t ? "\u{FFFF}unknown id" : $t->transliterate(text($fields[2])));
            break;
        case 'iconv':
            $c = (string) @iconv('UTF-8', 'ASCII//TRANSLIT', text($fields[1]));
            out(1 < strlen($c) ? ltrim($c, '\'`"^~') : ('' !== $c ? $c : '?'));
            break;
        default:
            fwrite(STDERR, "unknown request: $line");
            exit(1);
    }
}
