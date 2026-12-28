<?php

declare(strict_types=1);

namespace RiceMath\AstroObs;

/** The result of a propagate call: value, standard deviation, note and the gradient. */
final readonly class PropagateResult
{
    /** @param list<float> $gradient */
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public array $gradient,
    ) {
    }
}
