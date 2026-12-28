<?php

declare(strict_types=1);

namespace RiceMath\Conjunction;

/** Convert between PHP values and C data, and make the calls. Used by the generated class. */
final class Marshal
{
    /**
     * Call one plain C function.
     *
     * @param list<mixed> $args objects (structs), floats, ints, arrays of floats or null
     * @param string $out 'float' or the class name of a result struct
     */
    public static function call(string $function, bool $narrow, array $args, string $out): mixed
    {
        $ffi = Loader::ffi();
        $suffix = $narrow ? '_f32' : '';
        $keep = [];
        $c = [];
        foreach ($args as $value) {
            if ($value instanceof ByValue) {
                $struct = self::toC($ffi, $value->value, $narrow);
                $keep[] = $struct;
                $c[] = $struct;
            } elseif (is_object($value)) {
                $struct = self::toC($ffi, $value, $narrow);
                $keep[] = $struct;
                $c[] = \FFI::addr($struct);
            } elseif (is_array($value)) {
                $array = self::floatArray($ffi, $value, $narrow);
                $keep[] = $array;
                $c[] = $array;
            } else {
                $c[] = $value;
            }
        }
        $result = $out === 'float'
            ? $ffi->new($narrow ? 'float' : 'double')
            : $ffi->new($out::CTYPE . $suffix);
        $detail = $ffi->new('rm_conjunction_error_detail');
        $status = $ffi->$function(...$c, ...[\FFI::addr($result), \FFI::addr($detail)]);
        if ($status !== 0) {
            throw ConjunctionException::fromDetail($status, $detail);
        }
        return $out === 'float' ? (float) $result->cdata : self::fromC($out, $result);
    }

    /** Mark a struct argument that the C function takes by value. */
    public static function byValue(object $value): ByValue
    {
        return new ByValue($value);
    }

    /**
     * Call one propagation function.
     *
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $correlation
     */
    public static function propagate(
        string $function,
        bool $narrow,
        array $value,
        array $stdDev,
        ?array $correlation,
        int $inputs,
        int $outputs,
    ): Propagated {
        if (count($value) !== $inputs) {
            throw ConjunctionException::invalid('value', "expected $inputs values");
        }
        if (count($stdDev) !== $inputs) {
            throw ConjunctionException::invalid('stdDev', "expected $inputs standard deviations");
        }
        $ffi = Loader::ffi();
        $type = $narrow ? 'float' : 'double';
        $flat = null;
        if ($correlation !== null) {
            $flat = [];
            foreach ($correlation as $row) {
                foreach ($row as $cell) {
                    $flat[] = $cell;
                }
            }
            if (count($flat) !== $inputs * $inputs) {
                throw ConjunctionException::invalid('correlation', "expected $inputs rows of $inputs");
            }
        }
        $v = self::floatArray($ffi, array_values($value), $narrow);
        $s = self::floatArray($ffi, array_values($stdDev), $narrow);
        $r = $flat === null ? null : self::floatArray($ffi, $flat, $narrow);
        $ov = $ffi->new($type . '[' . $outputs . ']');
        $os = $ffi->new($type . '[' . $outputs . ']');
        $gradient = $ffi->new($type . '[' . ($outputs * $inputs) . ']');
        $note = $ffi->new('int32_t[' . $outputs . ']');
        $detail = $ffi->new('rm_conjunction_error_detail');
        $status = $ffi->$function($v, $s, $r, $ov, $os, $gradient, $note, \FFI::addr($detail));
        if ($status !== 0) {
            throw ConjunctionException::fromDetail($status, $detail);
        }
        $values = [];
        $devs = [];
        $notes = [];
        for ($k = 0; $k < $outputs; $k++) {
            $values[] = (float) $ov[$k];
            $devs[] = (float) $os[$k];
            $notes[] = (int) $note[$k];
        }
        $grad = [];
        for ($k = 0; $k < $outputs; $k++) {
            $row = [];
            for ($i = 0; $i < $inputs; $i++) {
                $row[] = (float) $gradient[$k * $inputs + $i];
            }
            $grad[] = $row;
        }
        return new Propagated($values, $devs, $notes, $grad);
    }

    /**
     * Check the length of an array argument.
     *
     * @param list<float> $array
     * @return list<float>
     */
    public static function exact(array $array, int $length, string $name): array
    {
        if (count($array) !== $length) {
            throw ConjunctionException::invalid($name, "expected $length numbers, found " . count($array));
        }
        return array_values($array);
    }

    /** Make a C struct from a PHP value object. */
    public static function toC(\FFI $ffi, object $value, bool $narrow): \FFI\CData
    {
        $struct = $ffi->new($value::CTYPE . ($narrow ? '_f32' : ''));
        self::fill($struct, $value);
        return $struct;
    }

    private static function fill(\FFI\CData $struct, object $value): void
    {
        foreach ($value::FIELDS as $cName => $property) {
            $item = $value->$property;
            if (is_array($item)) {
                foreach (array_values($item) as $k => $number) {
                    $struct->$cName[$k] = (float) $number;
                }
            } elseif (is_object($item)) {
                self::fill($struct->$cName, $item);
            } else {
                $struct->$cName = $item;
            }
        }
    }

    /** Make a PHP value object from a C struct. */
    public static function fromC(string $class, \FFI\CData $struct): object
    {
        $args = [];
        foreach ($class::FIELDS as $cName => $property) {
            $shape = $class::SHAPE[$cName] ?? null;
            if (is_int($shape)) {
                $list = [];
                for ($k = 0; $k < $shape; $k++) {
                    $list[] = (float) $struct->$cName[$k];
                }
                $args[$property] = $list;
            } elseif (is_string($shape)) {
                $args[$property] = self::fromC($shape, $struct->$cName);
            } else {
                $args[$property] = $struct->$cName;
            }
        }
        return new $class(...$args);
    }

    /** @param list<float> $values */
    private static function floatArray(\FFI $ffi, array $values, bool $narrow): \FFI\CData
    {
        $array = $ffi->new(($narrow ? 'float' : 'double') . '[' . max(1, count($values)) . ']');
        foreach (array_values($values) as $k => $number) {
            $array[$k] = (float) $number;
        }
        return $array;
    }
}

/** A struct argument that the C function takes by value. */
final class ByValue
{
    public function __construct(public readonly object $value)
    {
    }
}
