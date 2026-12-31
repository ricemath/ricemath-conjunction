<?php

declare(strict_types=1);

// The page: no "in preparation" line, every function named, no false claim, and each example
// runs and prints the output that the page shows.

require __DIR__ . '/lib.php';

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still has the in-preparation line');
check(!str_contains($page, 'composer require ricemath/'), 'the page has a composer require command');
foreach (['Maven Central', 'Packagist', 'NuGet'] as $index) {
    check(preg_match('/(?:is|are) on ' . $index . '/i', $page) !== 1, "the page says that the package is on $index");
}
foreach (['## Install', '## Quick start', '## Errors', '## Functions', '## Release notes', 'ffi.enable', 'preload'] as $needle) {
    check(str_contains($page, $needle), "the page lacks: $needle");
}

// Each wrapped function has a line on the page; unwrapped functions need a reason.
$excluded = [];
foreach (rows(dirname(__DIR__) . '/not-in-this-package.tsv') as $cells) {
    check(count($cells) === 2 && trim($cells[1]) !== '', 'each excluded function needs a reason');
    $excluded[$cells[0]] = true;
}
$names = header_functions();
check(count($names) > 0, 'the headers have no function: the test cannot run');
foreach ($names as $name) {
    $method = camel(preg_replace('/_f32$/', 'F32', $name) ?? $name);
    if (method_exists(RiceMath\Conjunction\Conjunction::class, $method)) {
        check(str_contains($page, "`$method`"), "the page has no line for $method");
    } else {
        check(isset($excluded["rm_conjunction_$name"]), "function $name has no PHP call and no reason");
    }
}

// Each example (a php block that a text block "Output:" follows) runs and agrees with its output.
$count = preg_match_all('/```php\n(.*?)```\n\nOutput:\n\n```text\n(.*?)```/s', $page, $found, PREG_SET_ORDER);
check($count >= 2, 'the page needs at least two examples with output');
$dir = REPO . '/target/php';
if (!is_dir($dir)) {
    mkdir($dir, 0o777, true);
}
foreach ($found as $k => [, $code, $expected]) {
    $loader = var_export(dirname(__DIR__) . '/src/autoload.php', true);
    $code = str_replace("require 'vendor/autoload.php';", "require $loader;", $code);
    $file = "$dir/example$k.php";
    file_put_contents($file, $code);
    $cmd = [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', '-d', 'display_errors=1', $file];
    $process = proc_open($cmd, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes);
    $out = stream_get_contents($pipes[1]);
    $err = stream_get_contents($pipes[2]);
    $status = proc_close($process);
    check($status === 0 && $err === '', "example $k failed: $err");
    check($out === $expected, "example $k output differs: " . json_encode($out) . ' vs ' . json_encode($expected));
}
echo "page examples run: $count\n";
finish('page');
