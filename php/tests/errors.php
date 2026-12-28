<?php

declare(strict_types=1);

// Errors: kind, field, reason, position, and the checks that the package makes itself.

require __DIR__ . '/lib.php';

use RiceMath\Conjunction\{Conjunction, ConjunctionException, ErrorKind, State};

$a = new State([7000.0, 0.0, 0.0], [0.0, 7.5, 0.0]);
$same = new State([7001.0, 0.0, 0.0], [0.0, 7.5, 0.0]);

try {
    Conjunction::normalInterval(2.0, 1.0);
    check(false, 'normalInterval(2, 1) must fail');
} catch (ConjunctionException $error) {
    check($error->kind === ErrorKind::InvalidInput, 'kind is InvalidInput');
    check($error->field === 'hi', 'field is hi, got ' . $error->field);
    check($error->reason !== '', 'reason is not empty');
    check(str_contains($error->getMessage(), 'InvalidInput') && str_contains($error->getMessage(), $error->reason), 'message');
    check($error->status === ($error->kind->value + 256 * $error->position), 'status = kind + 256 * position');
    check($error->position >= 1, 'position of the argument');
}

try {
    Conjunction::closestApproach($a, $same);
    check(false, 'equal velocities must fail');
} catch (ConjunctionException $error) {
    check($error->kind === ErrorKind::NoValue, 'equal velocities: NoValue, got ' . $error->kind->name);
}

try {
    Conjunction::pcMonteCarlo($a, array_fill(0, 36, 0.0), 0.0, array_fill(0, 12, 0.0), 0.05);
    check(false, 'zero radius must fail');
} catch (ConjunctionException $error) {
    check($error->field === 'r', 'monte carlo field r');
}

try {
    Conjunction::pcMonteCarloF32($a, array_fill(0, 36, 0.0), 1.0, array_fill(0, 12, 0.0), 1.0);
    check(false, 'alpha one must fail');
} catch (ConjunctionException $error) {
    check($error->field === 'alpha', 'monte carlo f32 field alpha');
}

try {
    Conjunction::pcMonteCarlo($a, [1.0, 2.0], 1.0, [0.0], 0.05);
    check(false, 'short covariance must fail');
} catch (ConjunctionException $error) {
    check($error->kind === ErrorKind::InvalidInput && $error->field === 'covariance', 'short covariance is refused');
}

try {
    Conjunction::normalQuantileF32(2.0);
    check(false, 'quantile of 2 must fail');
} catch (ConjunctionException $error) {
    check($error->kind === ErrorKind::InvalidInput, 'f32 error kind');
}

try {
    Conjunction::normalIntervalPropagate([1.0], [0.1]);
    check(false, 'wrong count must fail');
} catch (ConjunctionException $error) {
    check($error->field === 'value', 'propagate wrong count names value');
}

try {
    Conjunction::normalIntervalPropagate([-1.0, 2.0], [0.1, -0.1]);
    check(false, 'negative standard deviation must fail');
} catch (ConjunctionException $error) {
    check($error->kind === ErrorKind::InvalidInput && $error->field === 'std_dev', 'negative std_dev names std_dev, got ' . $error->field);
}

check(ErrorKind::fromStatus(1 + 256 * 3) === ErrorKind::InvalidInput, 'kind of a status');
check(ErrorKind::fromStatus(99) === ErrorKind::UnknownError, 'unknown status');
check(Conjunction::errorKind(257) === 1, 'C error_kind');
check(Conjunction::errorKindName(257) === 'invalid_input', 'C error_kind_name');
check(Conjunction::version() !== '', 'version');
check(Conjunction::noteText(1) !== '', 'note text');

$result = Conjunction::normalQuantilePropagate([0.975], [0.001]);
check($result->notes === [0] && !$result->hasNote(), 'clean note');
check(abs($result->values[0] - 1.959963984540054) < 1e-12, 'quantile value');
check(abs($result->stdDevs[0] - 0.0171101) < 1e-6, 'quantile standard deviation');
finish('errors');
