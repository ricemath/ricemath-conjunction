<?php

declare(strict_types=1);

namespace RiceMath\Conjunction;

/** The one exception of the package. It has the fields of the C error detail. */
final class ConjunctionException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly int $status = 0,
        public readonly int $position = 0,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
    ) {
        $text = $kind->name . ($field !== '' ? ' ' . $field : '') . ': ' . $reason;
        parent::__construct($text, $status);
    }

    /** Make an exception from a C status and the error detail struct. */
    public static function fromDetail(int $status, \FFI\CData $detail): self
    {
        return new self(
            ErrorKind::fromStatus($status),
            \FFI::string($detail->field),
            \FFI::string($detail->reason),
            $status,
            intdiv($status, 256),
            (int) $detail->set,
            (int) $detail->expected,
            (int) $detail->found,
            (int) $detail->index,
            (float) $detail->expected_value,
            (float) $detail->found_value,
        );
    }

    /** Make an exception for an input that the package rejects before the C call. */
    public static function invalid(string $field, string $reason): self
    {
        return new self(ErrorKind::InvalidInput, $field, $reason, 1);
    }
}
