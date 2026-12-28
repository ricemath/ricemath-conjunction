<?php

declare(strict_types=1);

// Replay the data that the Java tests replay, with the same tolerances, in double and float.

require __DIR__ . '/lib.php';

use RiceMath\Conjunction\{Conjunction, ConjunctionException, State};

$data = REPO . '/tests/data/';
$tested = [];

/** Build one object of a value class from numbers. @return array{object, int} */
function make(string $class, array $tok, int $i): array
{
    $args = [];
    foreach ($class::FIELDS as $cName => $property) {
        $shape = $class::SHAPE[$cName] ?? null;
        if (is_int($shape)) {
            $list = [];
            for ($k = 0; $k < $shape; $k++) {
                $list[] = num($tok[$i++]);
            }
            $args[$property] = $list;
        } elseif (is_string($shape)) {
            [$args[$property], $i] = make($shape, $tok, $i);
        } else {
            $args[$property] = num($tok[$i++]);
        }
    }
    return [new $class(...$args), $i];
}

/** Build the arguments of a wrapper method from the numbers of a data row. @return list<mixed> */
function arguments(ReflectionMethod $method, array $tok): array
{
    $args = [];
    $i = 0;
    foreach ($method->getParameters() as $parameter) {
        $type = $parameter->getType()?->getName() ?? '';
        if ($type === 'float') {
            $args[] = num($tok[$i++]);
        } else {
            [$object, $i] = make($type, $tok, $i);
            $args[] = $object;
        }
    }
    return $args;
}

/** Return the named number of a result. */
function part(mixed $result, string $variant): float
{
    if (is_float($result)) {
        return $result;
    }
    $alias = ['low' => 'lo', 'high' => 'hi', 'min' => 'lo', 'max' => 'hi'][$variant] ?? $variant;
    foreach ($result::FIELDS as $cName => $property) {
        if (is_array($result->$property)) {
            foreach ($result->$property as $k => $number) {
                if ($alias === $cName . '_' . ['x', 'y', 'z'][$k]) {
                    return $number;
                }
            }
        } elseif ($alias === $cName) {
            return (float) $result->$property;
        }
    }
    throw new RuntimeException("no part $variant");
}

/** Replay one file of the generic format. */
function replay_file(string $file, bool $narrow, array &$tested): int
{
    $eps = $narrow ? 2 ** -23 : 2 ** -52;
    $tiny = $narrow ? 2 ** -150 : 2 ** -1075;
    $count = 0;
    foreach (rows($file) as $row) {
        if (count($row) < 8) {
            continue;
        }
        $function = $row[0];
        $name = camel($function) . ($narrow ? 'F32' : '');
        $tested[$function] = true;
        $method = new ReflectionMethod(Conjunction::class, $name);
        $line = implode(' ', array_slice($row, 0, 4));
        try {
            $result = $method->invokeArgs(null, arguments($method, explode(' ', $row[2])));
            check($row[3] === '-', "expected an error: $line");
            $value = part($result, $row[1] === '-' ? '' : $row[1]);
            $bound = (float) $row[6] * $eps * (float) $row[5] + $tiny;
            $expected = num($row[4]);
            check(is_finite($value) && abs($value - $expected) <= $bound, "O replay $line: got $value, expected $expected, bound $bound");
            if ($row[7] !== '-') {
                $x = num($row[7]);
                check(abs($value - $x) <= $bound + abs($x - $expected), "X replay $line");
            }
        } catch (ConjunctionException $error) {
            [$kind, $field] = array_pad(explode(':', $row[3], 2), 2, null);
            check($kind === $error->kind->name, "error kind $line: got " . $error->kind->name);
            check($field === null || $field === $error->field, "error field $line: got " . $error->field);
            check($error->reason !== '', "reason $line");
        }
        $count++;
    }
    return $count;
}

$files = [
    ['/fixtures/values.tsv', false, 500], ['/fixtures/values_f32.tsv', true, 500],
    ['rtn.tsv', false, 1], ['rtn_f32.tsv', true, 1],
    ['encounter_rtn.tsv', false, 1], ['encounter_rtn_f32.tsv', true, 1],
    ['pc_shape.tsv', false, 1], ['pc_shape_f32.tsv', true, 1],
    ['pc_dilution.tsv', false, 1], ['pc_dilution_f32.tsv', true, 1],
    ['quantile.tsv', false, 1], ['quantile_f32.tsv', true, 1],
];
$total = 0;
foreach ($files as [$file, $narrow, $least]) {
    $path = str_starts_with($file, '/fixtures') ? REPO . '/tests' . $file : $data . $file;
    $count = replay_file($path, $narrow, $tested);
    check($count >= $least, "too few rows in $file: $count");
    $total += $count;
}
echo "reference replay: $total rows\n";

/** Replay the mahalanobis_3d rows. */
function distance3(string $file, bool $narrow, array &$tested): int
{
    $eps = $narrow ? 2 ** -23 : 2 ** -52;
    $tiny = $narrow ? 2 ** -126 : 2.2250738585072014e-308;
    $seen = 0;
    foreach (rows($file) as $cells) {
        if (!in_array($cells[0], ['mahalanobis_3d', 'mahalanobis_3d_tail'], true)) {
            continue;
        }
        $tested[$cells[0]] = true;
        $tail = $cells[0] === 'mahalanobis_3d_tail';
        $suffix = $narrow ? 'F32' : '';
        for ($i = 1; $i < count($cells); $i++) {
            [$input, $answer] = explode('|', $cells[$i]);
            $a = array_map('num', explode(' ', $input));
            $res = explode(' ', $answer);
            $seen++;
            $y = NAN;
            $error = null;
            try {
                if ($tail) {
                    $y = $narrow ? Conjunction::mahalanobis3dTailF32($a[0]) : Conjunction::mahalanobis3dTail($a[0]);
                } else {
                    $method = new ReflectionMethod(Conjunction::class, 'mahalanobis3d' . $suffix);
                    $y = $method->invokeArgs(null, arguments($method, explode(' ', $input)));
                }
            } catch (ConjunctionException $e) {
                check($e->kind->name === 'InvalidInput', "kind: $cells[$i]");
                $error = 'InvalidInput:' . $e->field;
            }
            if ($res[0] !== '-') {
                check($res[0] === $error, "expected $res[0]: $cells[$i] got " . ($error ?? 'none'));
                continue;
            }
            $o = num($res[1]);
            check($error === null && abs($y - $o) <= 64 * $eps * (float) $res[2] * abs($o) + $tiny, "distance3: $cells[$i] got $y");
        }
    }
    return $seen;
}

foreach ([['distance3.tsv', false], ['distance3_f32.tsv', true]] as [$file, $narrow]) {
    $seen = distance3($data . $file, $narrow, $tested);
    check($seen >= 100, "distance3 rows in $file: $seen");
    echo "distance3 $file: $seen cases\n";
}

// Monte Carlo: counts are exact, probabilities agree within 64 eps.
$checked = 0;
foreach (rows($data . 'monte_carlo.tsv') as $row) {
    $a = array_map('num', explode(' ', trim($row[2])));
    $expected = num($row[4]);
    $state = new State(array_slice($a, 0, 3), array_slice($a, 3, 3));
    $wide = Conjunction::pcMonteCarlo($state, array_slice($a, 6, 36), $a[42], array_slice($a, 44), $a[43]);
    $narrow = Conjunction::pcMonteCarloF32($state, array_slice($a, 6, 36), $a[42], array_slice($a, 44), $a[43]);
    $tested['pc_monte_carlo'] = true;
    if ($row[1] === 'hits') {
        check($wide->hits === (int) $expected && $narrow->hits === (int) $expected, "monte carlo hits: $row[1]");
    } else {
        $field = ['pc' => 'pc', 'low' => 'lo'][$row[1]] ?? 'hi';
        check(abs($wide->$field - $expected) <= 64 * 2 ** -52, "monte carlo f64 $row[1]");
        check(abs($narrow->$field - $expected) <= 64 * 2 ** -23, "monte carlo f32 $row[1]");
    }
    $checked++;
}
check($checked >= 40, "too few monte carlo rows: $checked");
$example = Conjunction::pcMonteCarlo(new State([0.0, 0.0, 0.0], [0.0, 1.0, 0.0]), array_fill(0, 36, 0.0), 1.0, array_fill(0, 12, 0.0), 0.05);
check($example->hits === 2 && $example->samples === 2 && $example->pc === 1.0 && abs($example->lo - 0.0397) < 1e-4, 'monte carlo page example');
echo "monte carlo replay: $checked rows\n";

/** Call the Measured form with one Measured for each input. */
function measured_call(string $plain, array $v, array $u): object
{
    $method = new ReflectionMethod(Conjunction::class, $plain . 'U');
    $args = [];
    $i = 0;
    foreach ($method->getParameters() as $parameter) {
        $type = $parameter->getType()?->getName();
        if ($type === RiceMath\Conjunction\MeasuredEncounter::class) {
            $fields = [];
            for ($k = 0; $k < 5; $k++, $i++) {
                $fields[] = new RiceMath\Conjunction\Measured($v[$i], $u[$i]);
            }
            $args[] = new RiceMath\Conjunction\MeasuredEncounter(...$fields);
        } else {
            $args[] = new RiceMath\Conjunction\Measured($v[$i], $u[$i]);
            $i++;
        }
    }
    return $method->invokeArgs(null, $args);
}

/** Return the named MeasuredOut of a result. */
function measured_part(object $result, string $part): object
{
    $names = ['lo' => 'lo', 'hi' => 'hi', 'pc' => 'pc', 'k' => 'k', 'var_major' => 'varMajor', 'var_minor' => 'varMinor', 'angle' => 'angle'];
    return $part === '' ? $result : $result->{$names[$part]};
}

// Propagation: the reference table, relative tolerance 1e-9 on value, standard deviation and gradient.
$checked = 0;
foreach (rows($data . 'uncertain_reference.tsv') as $c) {
    $viaMeasured = str_ends_with($c[0], '_u');
    $name = preg_replace('/_(propagate|u)$/', '', $c[0]);
    $variant = explode('/', $c[1]);
    $v = array_map('num', explode(' ', $c[2]));
    $u = array_map('num', explode(' ', $c[3]));
    $g = array_map('num', explode(' ', $c[4]));
    $n = count($v);
    $corr = null;
    if ($variant[0] === 'linked') {
        $corr = array_fill(0, $n, array_fill(0, $n, 1.0));
    }
    $part = $variant[1] ?? ($name === 'principal_2d' ? 'var_major' : '');
    $index = ['lo' => 0, 'hi' => 1, 'pc' => 0, 'k' => 1, 'var_major' => 0, 'var_minor' => 1, 'angle' => 2][$part] ?? 0;
    if ($viaMeasured) {
        $result = measured_call(camel($name), $v, $u);
        $r = measured_part($result, $part);
        $r = new RiceMath\Conjunction\Propagated([$r->value], [$r->stdDev], [$r->note], [array_fill(0, $n, NAN)]);
        $index = 0;
        $g = [];
    } else {
        $method = camel($name) . 'Propagate';
        $r = Conjunction::$method($v, $u, $corr);
    }
    $rel = static fn (float $x, float $y): bool => abs($x - $y) <= 1e-9 * abs($y) + 1e-300;
    check($rel($r->values[$index], num($c[6])), "propagate value $c[0] $c[1]");
    check($rel($r->stdDevs[$index], num($c[5])), "propagate std_dev $c[0] $c[1]");
    foreach ($g as $i => $expected) {
        check($rel($r->gradient[$index][$i], $expected), "propagate gradient $c[0] $c[1] $i");
    }
    if ($viaMeasured) {
        $tested[$name . '_u'] = true;
        $checked++;
        continue;
    }
    $plain = camel($name);
    $same = (new ReflectionMethod(Conjunction::class, $plain))->getParameters()[0]->getType()?->getName() === 'float';
    if ($same) {
        $tested[$name] = true;
    }
    $tested[$name . '_propagate'] = true;
    $checked++;
}
check($checked >= 40, "too few propagation rows: $checked");
echo "propagation replay: $checked rows\n";

// A function with no replay data is named here with the reason. It is not a failure.
foreach (header_functions() as $name) {
    $base = preg_replace('/_f32$/', '', $name);
    if (!isset($tested[$base]) && !isset($tested[preg_replace('/_propagate$/', '', $base)])) {
        echo "no replay data: $base (reason: no row in tests/fixtures or tests/data; the checks in errors.php and the page example call it)\n";
    }
}
finish('replay');
