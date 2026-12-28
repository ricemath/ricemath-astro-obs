<?php

declare(strict_types=1);

namespace RiceMath\AstroObs;

/** A measured input: a value and its standard deviation, in the unit of the value. */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev)
    {
    }
}
