<?php

declare(strict_types=1);

// Given the C headers, when this test runs, then each function has a call in the wrapper or a line
// in php/not-in-this-package.tsv. The names come from the headers when the test runs.

require __DIR__ . '/bootstrap.php';

$names = [];
foreach (glob('capi/include/*.h') ?: [] as $header) {
    preg_match_all('/^(?:const\s+)?[a-z_0-9]+\s*\*?\s*(rm_astro_?obs_\w+)\(/m', (string) file_get_contents($header), $m);
    array_push($names, ...$m[1]);
}
$names = array_values(array_unique($names));
check(count($names) > 0, 'no function found in the C headers');

$omitted = [];
foreach (dataLines('php/not-in-this-package.tsv') as $line) {
    $parts = explode("\t", $line);
    check(count($parts) === 2 && trim($parts[1]) !== '', 'bad line in not-in-this-package.tsv: ' . $line);
    $omitted[$parts[0]] = true;
}
$wrapper = (string) file_get_contents('php/src/AstroObs.php');
$missing = 0;
foreach ($names as $name) {
    if (!isset($omitted[$name]) && !str_contains($wrapper, "Native::call('" . $name . "'")) {
        $missing++;
        check(false, 'no wrapper call and no reason for ' . $name);
    }
}
foreach (array_keys($omitted) as $name) {
    check(in_array($name, $names, true), 'not-in-this-package.tsv names an unknown function: ' . $name);
}
echo 'coverage: ', count($names), ' C functions, ', count($omitted), " with a reason, $missing missing\n";
finish('coverage');
