<?php

declare(strict_types=1);

namespace RiceMath\AstroObs;

/** Load the C library and call its functions. */
final class Native
{
    private const LIBRARY = 'libricemath_astro_obs_capi';
    private const BUFFER = 65536;

    private static ?\FFI $ffi = null;

    /** @var array<string, list<array{string, string}>> */
    private static array $specs = [];

    /** Return the FFI object; the library loads at the first call. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load();
    }

    /** Return the file name of the library for this system. */
    private static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => self::LIBRARY . '.dylib',
            'Windows' => 'ricemath_astro_obs_capi.dll',
            default => self::LIBRARY . '.so',
        };
    }

    /** Load the library: the variable RICEMATH_ASTRO_OBS_LIB, then php/lib, then the system. */
    private static function load(): \FFI
    {
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $name = self::fileName();
        $candidates = [];
        $variable = getenv('RICEMATH_ASTRO_OBS_LIB');
        if (is_string($variable) && $variable !== '') {
            $candidates['RICEMATH_ASTRO_OBS_LIB=' . $variable] = $variable;
        }
        $local = dirname(__DIR__) . '/lib/' . $name;
        $candidates['php/lib: ' . $local] = $local;
        $candidates['system search: ' . $name] = $name;
        $tried = [];
        foreach ($candidates as $label => $path) {
            try {
                if (str_contains($path, '/') && !is_file($path)) {
                    throw new \RuntimeException('no such file');
                }
                return \FFI::cdef($declarations, $path);
            } catch (\Throwable $error) {
                $tried[] = $label . ' (' . $error->getMessage() . ')';
            }
        }
        throw new \RuntimeException(
            'cannot load the C library; tried: ' . implode('; ', $tried)
            . '. Is ffi.enable set to 1 or preload?'
        );
    }

    /**
     * Parse a C parameter list.
     *
     * @return list<array{string, string}>
     */
    private static function parse(string $params): array
    {
        $out = [];
        foreach ($params === '' ? [] : explode(', ', $params) as $text) {
            preg_match('/^(.*?)(\w+)$/', $text, $m);
            $out[] = [trim($m[1]), $m[2]];
        }
        return $out;
    }

    /**
     * Make a C array from a PHP list.
     *
     * @param array<int, float|int> $values
     */
    private static function array(\FFI $ffi, string $element, array $values): \FFI\CData
    {
        $buffer = $ffi->new($element . '[' . max(1, count($values)) . ']');
        $i = 0;
        foreach ($values as $v) {
            $buffer[$i++] = $element === 'int32_t' ? (int) $v : (float) $v;
        }
        return $buffer;
    }

    /**
     * Call a C function; the parameter list says how to pass and read each value.
     *
     * @param array<int, mixed> $args
     */
    public static function call(string $function, string $params, array $args): mixed
    {
        $ffi = self::ffi();
        $spec = self::$specs[$params] ??= self::parse($params);
        $c = [];
        $outs = [];
        $types = [];
        $detail = null;
        $ai = 0;
        $n = 0;
        for ($i = 0, $count = count($spec); $i < $count; $i++) {
            [$type, $name] = $spec[$i];
            if (str_contains($type, 'error_detail')) {
                $detail = $ffi->new('rm_astroobs_error_detail');
                $c[] = \FFI::addr($detail);
            } elseif ($name === 'settings') {
                $c[] = $args[$ai++]->bytes();
            } elseif ($type === 'const char *') {
                $text = (string) $args[$ai++];
                $buffer = $ffi->new('char[' . (strlen($text) + 1) . ']');
                \FFI::memcpy($buffer, $text, strlen($text));
                $c[] = $buffer;
            } elseif ($type === 'char *') {
                $outs['buffer'] = $ffi->new('char[' . self::BUFFER . ']');
                $c[] = $outs['buffer'];
                $c[] = self::BUFFER;
                $i++;
            } elseif (str_starts_with($type, 'const ') && str_ends_with($type, '*')) {
                $element = trim(substr($type, 6, -1));
                $list = $args[$ai++];
                if ($list === null) {
                    $c[] = null;
                    continue;
                }
                $n = count($list);
                $c[] = self::array($ffi, $element, $list);
                if (isset($spec[$i + 1]) && $spec[$i + 1][1] === $name . '_len') {
                    $c[] = $n;
                    $i++;
                }
            } elseif (str_ends_with($type, '*')) {
                $base = trim(substr($type, 0, -1));
                if ($name === 'out_grad') {
                    $outs[$name] = $ffi->new($base . '[' . max(1, $n) . ']');
                    $c[] = $outs[$name];
                } else {
                    $outs[$name] = $ffi->new($base);
                    $types[$name] = $base;
                    $c[] = \FFI::addr($outs[$name]);
                }
            } elseif (str_starts_with($type, 'rm_measured')) {
                $m = $ffi->new($type);
                $m->value = $args[$ai]->value;
                $m->std_dev = $args[$ai++]->stdDev;
                $c[] = $m;
            } elseif ($type === 'int32_t') {
                $c[] = (int) $args[$ai++];
            } else {
                $c[] = (float) $args[$ai++];
            }
        }
        $status = $ffi->$function(...$c);
        if ($detail === null) {
            return $status;
        }
        if ($status !== 0) {
            throw AstroObsException::fromDetail($status, $detail);
        }
        return self::result($ffi, $outs, $types, $n);
    }

    /**
     * Build the result of a call from its output values.
     *
     * @param array<string, \FFI\CData> $outs
     * @param array<string, string> $types
     */
    private static function result(\FFI $ffi, array $outs, array $types, int $n): mixed
    {
        if (isset($outs['out_grad'])) {
            $gradient = [];
            for ($i = 0; $i < $n; $i++) {
                $gradient[] = $outs['out_grad'][$i];
            }
            return new PropagateResult(
                $outs['out_value']->cdata,
                $outs['out_std_dev']->cdata,
                $outs['out_note']->cdata,
                $gradient,
            );
        }
        if ($outs === []) {
            return null;
        }
        $out = reset($outs);
        $type = $types[array_key_first($outs)] ?? '';
        return match (true) {
            isset($outs['buffer']) => \FFI::string($outs['buffer']),
            $type === 'rm_measured_out', $type === 'rm_measured_out_f32' => new MeasuredResult(
                $out->value,
                $out->std_dev,
                $out->note,
                (string) $ffi->rm_astro_obs_note_text($out->note),
            ),
            str_starts_with($type, 'rm_astroobs_line_fit') => new LineFit($out->slope, $out->intercept),
            $type === 'rm_astroobs_key_info' => new KeyInfo(
                $out->kind,
                $out->default_value,
                $out->min,
                $out->max,
                \FFI::string($out->key),
                \FFI::string($out->default_name),
                \FFI::string($out->unit),
                \FFI::string($out->citation),
                \FFI::string($out->locator),
                \FFI::string($out->text),
            ),
            default => $out->cdata,
        };
    }
}
