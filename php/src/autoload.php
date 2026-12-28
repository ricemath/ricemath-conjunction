<?php

declare(strict_types=1);

// Load the package without Composer: require this file once.

spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Conjunction\\';
    if (str_starts_with($class, $prefix)) {
        $file = __DIR__ . '/' . substr($class, strlen($prefix)) . '.php';
        if (is_file($file)) {
            require_once $file;
        }
    }
});

require_once __DIR__ . '/Types.php';
