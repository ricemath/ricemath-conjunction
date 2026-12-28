<?php

declare(strict_types=1);

// Each function of the C headers needs a wrapper method or a line in not-in-this-package.tsv.

require __DIR__ . '/lib.php';

$names = header_functions();
check(count($names) > 0, 'the headers have no function: the test cannot run');

$source = (string) file_get_contents(dirname(__DIR__) . '/src/Conjunction.php');
$excluded = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if ($line === '' || $line[0] === '#') {
        continue;
    }
    $cells = explode("\t", $line);
    check(count($cells) === 2 && trim($cells[1]) !== '', "bad line in not-in-this-package.tsv: $line");
    $excluded[$cells[0]] = true;
}

$wrapped = 0;
foreach ($names as $name) {
    $method = camel(preg_replace('/_f32$/', 'F32', $name) ?? $name);
    $has = preg_match('/public static function ' . preg_quote($method, '/') . '\(/', $source) === 1;
    if ($has) {
        $wrapped++;
        check(method_exists(RiceMath\Conjunction\Conjunction::class, $method), "no method $method");
    } else {
        check(isset($excluded["rm_conjunction_$name"]), "function rm_conjunction_$name has no PHP call and no line in not-in-this-package.tsv");
    }
}
foreach (array_keys($excluded) as $name) {
    check(in_array(preg_replace('/^rm_conjunction_/', '', $name), $names, true), "not-in-this-package.tsv names a function that the headers do not have: $name");
}
echo "functions in the headers: " . count($names) . ", wrapped: $wrapped, excluded: " . count($excluded) . "\n";
finish('coverage');
