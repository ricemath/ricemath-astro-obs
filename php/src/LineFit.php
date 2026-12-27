<?php

declare(strict_types=1);

namespace RiceMath\AstroObs;

/** A fitted line. */
final readonly class LineFit
{
    public function __construct(public float $slope, public float $intercept)
    {
    }
}
