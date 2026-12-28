<?php

declare(strict_types=1);

// Shared helpers of the test programs. Run each test from the root of the repository.

error_reporting(E_ALL);
ini_set('display_errors', '1');

spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\AstroObs\\';
    if (str_starts_with($class, $prefix)) {
        require dirname(__DIR__) . '/src/' . substr($class, strlen($prefix)) . '.php';
    }
});

$GLOBALS['failures'] = 0;

function check(bool $ok, string $message): void
{
    if (!$ok) {
        $GLOBALS['failures']++;
        fwrite(STDERR, 'FAIL: ' . $message . "\n");
    }
}

function finish(string $name): never
{
    if ($GLOBALS['failures'] > 0) {
        fwrite(STDERR, $name . ': ' . $GLOBALS['failures'] . " failures\n");
        exit(1);
    }
    echo $name, ": all passed\n";
    exit(0);
}

function camel(string $text): string
{
    $words = explode('_', $text);
    return array_shift($words) . implode('', array_map('ucfirst', $words));
}

function parseNumber(string $text): float
{
    return match ($text) {
        'nan' => NAN,
        'inf' => INF,
        '-inf' => -INF,
        default => (float) $text,
    };
}

/** Return the data lines of a tab file, without comment lines and the header line. */
function dataLines(string $path): array
{
    $lines = file($path, FILE_IGNORE_NEW_LINES);
    if ($lines === false) {
        throw new RuntimeException('cannot read ' . $path);
    }
    return array_values(array_filter(
        $lines,
        static fn (string $l): bool => $l !== '' && $l[0] !== '#' && !str_starts_with($l, 'function'),
    ));
}

/**
 * Call a function of the package by its C name (without the prefix) with plain numbers.
 *
 * @param list<float> $values
 */
function invoke(string $name, array $values, bool $single, bool $wire): mixed
{
    $method = camel($name) . ($single ? 'F32' : '');
    if ($name === 'langley_fit') {
        $length = $wire ? (int) $values[0] : intdiv(count($values), 2);
        $start = $wire ? 1 : 0;
        $args = [array_slice($values, $start, $length), array_slice($values, $start + $length)];
    } elseif ($name === 'ozone_cross_section_interpolated' || $name === 'ozone_optical_depth_from_table') {
        $nx = (int) $values[0];
        $ny = (int) $values[1];
        $args = [array_slice($values, 2, $nx), array_slice($values, 2 + $nx, $ny)];
        foreach (array_slice($values, 2 + $nx + $ny) as $v) {
            $args[] = $v;
        }
    } elseif ($name === 'magnitude_total') {
        $args = [$values];
    } else {
        $args = $values;
    }
    return RiceMath\AstroObs\AstroObs::$method(...$args);
}

/** @return list<float> */
function numbers(mixed $result): array
{
    if ($result instanceof RiceMath\AstroObs\LineFit) {
        return [$result->slope, $result->intercept];
    }
    return [(float) $result];
}
