<?php

declare(strict_types=1);

// Replay the data of the Java tests: the fixture rows with their bounds, the native bit replay,
// and the air mass formula table. Usage: php replay.php <fixture_results.tsv>

require __DIR__ . '/bootstrap.php';

use RiceMath\AstroObs\AstroObsException;
use RiceMath\AstroObs\ErrorKind;

function fixtureRows(): void
{
    $count = 0;
    foreach (['values.tsv', 'values_f32.tsv', 'seeing.tsv', 'seeing_f32.tsv'] as $file) {
        $single = str_contains($file, 'f32');
        foreach (dataLines('tests/fixtures/' . $file) as $line) {
            $c = explode("\t", $line);
            $a = [];
            for ($i = 2; $i < 10; $i++) {
                if ($c[$i] !== '-') {
                    $a[] = parseNumber($c[$i]);
                }
            }
            try {
                $values = numbers(invoke($c[0], $a, $single, false));
                check($c[10] === '-', 'expected error: ' . $line);
                $got = $values[$c[1] === 'intercept' ? 1 : 0];
                $expected = (float) $c[11];
                $bound = (float) $c[13] * ($single ? 2.0 ** -23 : 2.0 ** -52) * (float) $c[12];
                check(abs($got - $expected) <= $bound, 'O bound: ' . $line . ' got ' . $got);
                if ($c[14] !== '-') {
                    $x = (float) $c[14];
                    check(abs($got - $x) <= $bound + abs($x - $expected), 'X bound: ' . $line);
                }
            } catch (AstroObsException $e) {
                check($c[10] !== '-', 'unexpected error: ' . $line . ': ' . $e->getMessage());
                $error = explode(':', $c[10]);
                $kind = $error[0] === 'InvalidInput' ? ErrorKind::InvalidInput : ErrorKind::NoValue;
                check($e->kind === $kind, 'error kind: ' . $line);
                if (count($error) === 2) {
                    check($e->field === $error[1], 'error field: ' . $line);
                }
            }
            $count++;
        }
    }
    check($count > 3000, 'missing fixture rows');
    echo 'fixture replay: ', $count, " rows\n";
}

function sameBits(float $value, string $hex): bool
{
    if (is_nan($value)) {
        return is_nan(unpack('E', hex2bin(str_pad(strtolower($hex), 16, '0', STR_PAD_LEFT)))[1]);
    }
    return bin2hex(pack('E', $value)) === str_pad(strtolower($hex), 16, '0', STR_PAD_LEFT);
}

function nativeRows(string $path): void
{
    $source = (string) file_get_contents('wasm/src/lib.rs');
    $registry = explode('];', explode('pub const FUNCTION_NAMES:', $source, 2)[1], 2)[0];
    preg_match_all('/"([a-z_0-9]+)"/', $registry, $m);
    $names = $m[1];
    $lines = file($path, FILE_IGNORE_NEW_LINES);
    check($lines !== false && end($lines) === 'END ' . (count($lines) - 1), 'native stream incomplete');
    array_pop($lines);
    $covered = [];
    foreach ($lines as $line) {
        $c = explode("\t", $line);
        $name = $names[(int) $c[2]];
        $single = $c[1] === 'f32';
        $args = [];
        if ($c[4] !== '-') {
            foreach (explode(',', $c[4]) as $h) {
                $args[] = unpack('E', hex2bin(str_pad(strtolower($h), 16, '0', STR_PAD_LEFT)))[1];
            }
        }
        $status = (int) $c[6];
        try {
            $values = numbers(invoke($name, $args, $single, true));
            check($status === 0, 'expected native error: ' . $line);
            $bits = explode(',', $c[5]);
            check(count($values) === count($bits), 'native count: ' . $line);
            foreach ($values as $i => $v) {
                check(sameBits($v, $bits[$i] ?? ''), 'native bits: ' . $line);
            }
        } catch (AstroObsException $e) {
            check($status !== 0 && $e->kind === ErrorKind::fromCode($status), 'native kind: ' . $line);
            check($e->argument === intdiv($status, 256) - 1, 'native argument: ' . $line);
            check(($e->field === '' ? '-' : $e->field) === $c[7], 'native field: ' . $line);
        }
        $covered[$name . $c[1]] = true;
    }
    check(count($covered) === count($names) * 2, 'native coverage incomplete');
    echo 'native replay: ', count($lines), " rows, equal bits\n";
}

function airmassFormulas(): void
{
    $rows = 0;
    foreach (dataLines('tests/data/airmass_formulas.tsv') as $line) {
        $p = explode("\t", $line);
        $z = deg2rad((float) $p[1]);
        $want = (float) $p[2];
        $method = camel($p[0]);
        $got = RiceMath\AstroObs\AstroObs::$method($z);
        check(abs($got - $want) <= 1e-12 * max(abs($want), 1.0), 'airmass: ' . $line);
        $f = RiceMath\AstroObs\AstroObs::{$method . 'F32'}($z);
        check(abs($f - $want) <= 1e-4 * max(abs($want), 1.0), 'airmass single: ' . $line);
        $rows++;
    }
    check($rows === 111, 'airmass rows ' . $rows);
    try {
        RiceMath\AstroObs\AstroObs::airmassHardie(NAN);
        check(false, 'no exception for NaN');
    } catch (AstroObsException $e) {
        check(str_contains($e->getMessage(), 'zenith'), 'NaN message');
    }
    echo 'airmass formulas: ', $rows, " rows\n";
}

fixtureRows();
if (isset($argv[1])) {
    nativeRows($argv[1]);
}
airmassFormulas();
finish('replay');
