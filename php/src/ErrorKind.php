<?php

declare(strict_types=1);

namespace RiceMath\AstroObs;

/** The kind of an error of the C library: the low byte of a status code. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;

    /** Return the kind of a status code; a code that is not known gives UnknownError. */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code & 255) ?? self::UnknownError;
    }
}
