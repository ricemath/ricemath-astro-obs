<?php

declare(strict_types=1);

namespace RiceMath\AstroObs;

/** An error of the C library, with every field of the C error detail. */
final class AstroObsException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly int $statusCode,
        public readonly int $argument,
        public readonly string $field,
        public readonly string $reason,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
    ) {
        parent::__construct($kind->name . ': ' . $field . ': ' . $reason, $statusCode);
    }

    /** Make the exception from a status code and the C error detail. */
    public static function fromDetail(int $status, \FFI\CData $detail): self
    {
        $code = $detail->code !== 0 ? $detail->code : $status;
        return new self(
            ErrorKind::fromCode($code),
            $code,
            intdiv($code, 256) - 1,
            \FFI::string($detail->field),
            \FFI::string($detail->reason),
            $detail->set,
            $detail->expected,
            $detail->found,
            $detail->index,
            $detail->expected_value,
            $detail->found_value,
        );
    }
}
