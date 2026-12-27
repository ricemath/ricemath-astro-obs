<?php

declare(strict_types=1);

namespace RiceMath\AstroObs;

/** The settings block of the C library; the caller owns the bytes. */
final class Settings
{
    private function __construct(private readonly \FFI\CData $buffer)
    {
    }

    /** Make settings with the default values. */
    public static function create(): self
    {
        $ffi = Native::ffi();
        $size = $ffi->rm_astroobs_settings_size();
        if ($ffi->rm_astroobs_settings_align() > 16) {
            throw new \RuntimeException('settings need an alignment of more than 16 bytes');
        }
        $settings = new self($ffi->new('uint8_t[' . $size . ']'));
        AstroObs::settingsDefault($settings);
        return $settings;
    }

    /** Return the bytes for the C call. */
    public function bytes(): \FFI\CData
    {
        return $this->buffer;
    }
}
