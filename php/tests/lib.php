<?php

declare(strict_types=1);

// Small helpers for the test programs: no framework, exit code 1 on a failure.

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    throw new ErrorException($text, 0, $no, $file, $line);
});

require_once dirname(__DIR__) . '/src/autoload.php';

const REPO = __DIR__ . '/../..';

$GLOBALS['failures'] = [];
$GLOBALS['checks'] = 0;

/** Record one check. */
function check(bool $condition, string $message): void
{
    $GLOBALS['checks']++;
    if (!$condition) {
        $GLOBALS['failures'][] = $message;
        fwrite(STDERR, "FAIL: $message\n");
    }
}

/** End the program: print the counts and exit 1 when a check failed. */
function finish(string $name): never
{
    $failed = count($GLOBALS['failures']);
    echo "$name: {$GLOBALS['checks']} checks, $failed failed\n";
    exit($failed === 0 ? 0 : 1);
}

/** Parse a number of the data files. */
function num(string $text): float
{
    return match ($text) {
        'inf' => INF,
        '-inf' => -INF,
        'nan', '-nan' => NAN,
        default => (float) $text,
    };
}

/** Return the data rows of a file: lines that are not comments, headers or empty. @return list<list<string>> */
function rows(string $path): array
{
    $list = [];
    foreach (file($path, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if ($line === '' || $line[0] === '#' || str_starts_with($line, 'function' . "\t")) {
            continue;
        }
        $list[] = explode("\t", $line);
    }
    return $list;
}

/** Return the lower camel case name of a snake case name. */
function camel(string $text): string
{
    $parts = explode('_', $text);
    $head = array_shift($parts);
    return $head . implode('', array_map('ucfirst', $parts));
}

/** Return the C function names that the headers declare (without the prefix). @return list<string> */
function header_functions(): array
{
    $names = [];
    foreach (glob(REPO . '/capi/include/*.h') ?: [] as $file) {
        $text = (string) file_get_contents($file);
        preg_match_all('/(?:int32_t|const char \*)\s*rm_conjunction_(\w+)\(/', $text, $found);
        foreach ($found[1] as $name) {
            $names[$name] = true;
        }
    }
    return array_keys($names);
}

/** Return the library path of the test run. */
function library(): string
{
    $lib = getenv('RICEMATH_CONJUNCTION_LIB');
    return is_string($lib) ? $lib : '';
}
