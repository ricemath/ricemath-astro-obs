<?php

declare(strict_types=1);

// Given refused inputs, when the package calls C, then the exception keeps the detail fields.
// Also: measured calls, propagate calls and settings calls.

require __DIR__ . '/bootstrap.php';

use RiceMath\AstroObs\AstroObs;
use RiceMath\AstroObs\AstroObsException;
use RiceMath\AstroObs\ErrorKind;
use RiceMath\AstroObs\Measured;
use RiceMath\AstroObs\Settings;

try {
    AstroObs::airmassPlaneParallel(-1.0);
    check(false, 'accepted a negative zenith');
} catch (AstroObsException $e) {
    check($e->kind === ErrorKind::InvalidInput && $e->argument === 0, 'kind and argument');
    check($e->field === 'zenith' && $e->reason !== '', 'field and reason');
    check(str_contains($e->getMessage(), 'InvalidInput'), 'message');
}
try {
    AstroObs::langleyFit([1.0, 2.0], [3.0]);
    check(false, 'accepted a length mismatch');
} catch (AstroObsException $e) {
    check($e->field === 'magnitude' && $e->argument === 2, 'langley field');
    check($e->set === 0 && $e->expected === 0 && $e->found === 0 && $e->index === 0, 'detail zero');
}
check(AstroObs::airmassPlaneParallel(0.0) === 1.0, 'no recovery after an error');
check(AstroObs::version() !== '', 'version');
check(ErrorKind::fromCode(257) === ErrorKind::InvalidInput, 'kind of 257');
check(AstroObs::errorKindName(257) !== '', 'kind name');

$plain = AstroObs::airmassPlaneParallel(0.5);
$measured = AstroObs::airmassPlaneParallelU(new Measured(0.5, 0.01));
check($measured->value === $plain && $measured->stdDev > 0.0 && $measured->note === 0, 'measured');
check($measured->noteText === 'no report', 'note text');
$p = AstroObs::airmassPlaneParallelPropagate([0.5], [0.01], null);
check($p->value === $plain && abs($p->stdDev - $measured->stdDev) < 1e-15, 'propagate');
check(count($p->gradient) === 1, 'gradient');

$settings = Settings::create();
check(AstroObs::settingsKeyCount() > 0, 'settings key count');
$info = AstroObs::settingsInfo(0);
check($info->key !== '', 'key info');
$numeric = 0;
for ($i = 0; $i < AstroObs::settingsKeyCount(); $i++) {
    $key = AstroObs::settingsInfo($i);
    try {
        $value = AstroObs::settingsGet($settings, $key->key);
    } catch (AstroObsException) {
        continue; // a key that holds a name is read with settingsGetNamed
    }
    $numeric++;
    check($value === $key->defaultValue || is_nan($value), 'default of ' . $key->key);
}
check($numeric > 0, 'no numeric settings key');
check(str_contains(AstroObs::settingsWriteYaml($settings), 'astroobs'), 'settings yaml');
check(AstroObs::dawesLimitWith($settings, 100.0) > 0.0, 'settings call');
try {
    AstroObs::settingsGet($settings, 'no_such_key');
    check(false, 'accepted an unknown key');
} catch (AstroObsException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'unknown key kind');
}
finish('errors');
