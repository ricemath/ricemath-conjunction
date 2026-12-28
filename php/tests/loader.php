<?php

declare(strict_types=1);

// Loader: the order of the search and the text of the error.

require __DIR__ . '/lib.php';

use RiceMath\Conjunction\{Conjunction, ConjunctionException, ErrorKind, Loader};

$lib = library();
check($lib !== '' && is_file($lib), 'the test needs RICEMATH_CONJUNCTION_LIB to name the built library');

/** Run a PHP snippet in a new process with the given environment. @return array{int, string} */
function run_php(string $code, array $env): array
{
    $cmd = [PHP_BINARY, '-d', 'ffi.enable=1', '-r', $code];
    $process = proc_open($cmd, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env);
    $out = stream_get_contents($pipes[1]) . stream_get_contents($pipes[2]);
    return [proc_close($process), $out];
}

$boot = 'require ' . var_export(dirname(__DIR__) . '/src/autoload.php', true) . ';';
$path = ['PATH' => (string) getenv('PATH')];

[$code, $out] = run_php($boot . 'echo RiceMath\\Conjunction\\Conjunction::version();', $path + ['RICEMATH_CONJUNCTION_LIB' => $lib]);
check($code === 0 && $out !== '', 'the variable names a good library: ' . $out);

$bad = '/nonexistent/libricemath_conjunction_capi.so';
$catch = 'try { RiceMath\\Conjunction\\Conjunction::version(); } catch (RiceMath\\Conjunction\\ConjunctionException $e) { echo $e->kind->name, "|", $e->getMessage(); }';
[$code, $out] = run_php($boot . $catch, $path + ['RICEMATH_CONJUNCTION_LIB' => $bad]);
check(str_starts_with($out, 'LibraryNotFound|'), 'bad path gives LibraryNotFound: ' . $out);
check(str_contains($out, $bad), 'the message names the variable path');
check(str_contains($out, 'system library search'), 'the message names the system search');
check(str_contains($out, 'php/lib') || str_contains($out, '/lib/'), 'the message names the folder php/lib');

[$code, $out] = run_php($boot . $catch, $path);
check(str_starts_with($out, 'LibraryNotFound|') || $out === '', 'no variable: error or a library found by the system');

check(Loader::fileName() !== '', 'library file name');
Loader::reset();
check(Conjunction::version() !== '', 'load after reset');
finish('loader');
