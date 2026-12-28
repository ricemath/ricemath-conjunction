<?php

declare(strict_types=1);

namespace RiceMath\Conjunction;

/** The kind of an error. The value is the low byte of the C status. */
enum ErrorKind: int
{
    case LibraryNotFound = 0;
    case InvalidInput = 1;
    case NoValue = 2;
    case NoConvergence = 3;
    case NullPointer = 4;
    case Panic = 5;
    case UnknownError = 6;
    case Unavailable = 7;

    /** Return the kind of a C status code (the low byte). */
    public static function fromStatus(int $status): self
    {
        return self::tryFrom($status & 0xFF) ?? self::UnknownError;
    }
}
