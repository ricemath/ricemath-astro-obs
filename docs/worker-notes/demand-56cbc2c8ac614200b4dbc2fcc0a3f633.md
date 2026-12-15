Plan: port src/fluxdensity.rs and src/horizon.rs to Ada generic packages (Flux_Density, Horizon) in ada/src, same pattern as Chapman.
Add ada/tests/flux_horizon_tests.adb with fixture replay (f64 and f32, tolerance from the row) and ports of the Rust unit tests.
Register the suite in ada/tests/tests.ada. Why: owner decision D49, native Ada port.
- Read sources and the Chapman pattern; writing packages now.
- 2026-12-15T06:16:21Z launcher: no commit for 60 s; 215 s elapsed. Files changed so far: ada/src/ricemath_astro_obs-flux_density.adb, ada/src/ricemath_astro_obs-flux_density.ads, ada/src/ricemath_astro_obs-horizon.adb, ada/src/ricemath_astro_obs-horizon.ads, ada/tests/flux_horizon_tests.adb, ada/tests/flux_horizon_tests.ads, ada/tests/tests.ada, docs/worker-notes/demand-56cbc2c8ac614200b4dbc2fcc0a3f633.md.
