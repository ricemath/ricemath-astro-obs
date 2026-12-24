# Worker notes: ASTROOBS-ADA-USES-THE-MACHINE-EPSILON

Plan: replace every Ada `Real'Epsilon`, `Long_Float'Epsilon`, `Float'Epsilon` with the `'Model_Epsilon` form
(the Rust EPSILON equivalent). Only the chapman.adb stop rule and the Ada tests use it; no other number changes.
Then add a gate step in tools/gate.sh that fails on `'Epsilon` in ada/, a CHANGELOG line, and a docs note.
- Found: ada/src/ricemath_astro_obs-chapman.adb:137 (stop rule, factor 4 kept), 17 test hits in ada/tests/.
