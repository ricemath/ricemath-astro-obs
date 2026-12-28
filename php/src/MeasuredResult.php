<?php

declare(strict_types=1);

namespace RiceMath\AstroObs;

/** A measured result: value, standard deviation and the note of the library. */
final readonly class MeasuredResult
{
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public string $noteText,
    ) {
    }
}
