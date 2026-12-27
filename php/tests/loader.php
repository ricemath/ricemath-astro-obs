<?php

declare(strict_types=1);

// Given a bad RICEMATH_ASTRO_OBS_LIB, when the package loads, then the exception names what was
// tried, in the order: the variable, php/lib, the system search.

require __DIR__ . '/bootstrap.php';

$good = getenv('RICEMATH_ASTRO_OBS_LIB');
check(is_string($good) && is_file($good), 'the test needs RICEMATH_ASTRO_OBS_LIB');
$script = 'require ' . var_export(__DIR__ . '/bootstrap.php', true)
    . '; try { RiceMath\\AstroObs\\AstroObs::version(); echo "loaded"; }'
    . ' catch (RuntimeException $e) { echo $e->getMessage(); }';
$run = static function (array $env) use ($script): string {
    $cmd = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -r ' . escapeshellarg($script);
    $process = proc_open($cmd, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env);
    $out = (string) stream_get_contents($pipes[1]);
    proc_close($process);
    return $out;
};
$bad = $run(['RICEMATH_ASTRO_OBS_LIB' => '/nonexistent/libx.so']);
$first = strpos($bad, 'RICEMATH_ASTRO_OBS_LIB=/nonexistent/libx.so');
$second = strpos($bad, 'php/lib');
$third = strpos($bad, 'system search');
check($first !== false && $second !== false && $third !== false, 'message names every place: ' . $bad);
check($first < $second && $second < $third, 'order of the places');
check($run(['RICEMATH_ASTRO_OBS_LIB' => (string) $good]) === 'loaded', 'good library loads');
finish('loader');
