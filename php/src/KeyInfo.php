<?php

declare(strict_types=1);

namespace RiceMath\AstroObs;

/** The description of one settings key. */
final readonly class KeyInfo
{
    public function __construct(
        public int $kind,
        public float $defaultValue,
        public float $min,
        public float $max,
        public string $key,
        public string $defaultName,
        public string $unit,
        public string $citation,
        public string $locator,
        public string $text,
    ) {
    }
}
