<?php

declare(strict_types=1);

namespace RiceMath\Conjunction;

/** Find and load the C library. Order: RICEMATH_CONJUNCTION_LIB, php/lib/, system search. */
final class Loader
{
    private static ?\FFI $ffi = null;

    /** Return the FFI object of the C library; load it at the first call. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load();
    }

    /** Forget the loaded library (used by tests). */
    public static function reset(): void
    {
        self::$ffi = null;
    }

    /** Return the file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_conjunction_capi.dylib',
            'Windows' => 'ricemath_conjunction_capi.dll',
            default => 'libricemath_conjunction_capi.so',
        };
    }

    private static function load(): \FFI
    {
        if (!extension_loaded('ffi')) {
            throw new ConjunctionException(
                ErrorKind::LibraryNotFound,
                'ffi',
                'the PHP extension ffi is not loaded; enable it and set ffi.enable (see the page)',
            );
        }
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach (self::candidates() as [$label, $path]) {
            if ($path === null) {
                $tried[] = $label;
                continue;
            }
            try {
                return \FFI::cdef($declarations, $path);
            } catch (\FFI\Exception $error) {
                $tried[] = $label . ' (' . $path . '): ' . $error->getMessage();
            }
        }
        throw new ConjunctionException(
            ErrorKind::LibraryNotFound,
            'RICEMATH_CONJUNCTION_LIB',
            'the C library was not found. Tried: ' . implode('; ', $tried),
        );
    }

    /** @return list<array{string, string|null}> */
    private static function candidates(): array
    {
        $env = getenv('RICEMATH_CONJUNCTION_LIB');
        $local = dirname(__DIR__) . '/lib/' . self::fileName();
        return [
            is_string($env) && $env !== ''
                ? ['RICEMATH_CONJUNCTION_LIB', $env]
                : ['RICEMATH_CONJUNCTION_LIB is not set', null],
            is_file($local)
                ? ['folder php/lib', $local]
                : ['no file ' . $local, null],
            ['system library search', self::fileName()],
        ];
    }
}
