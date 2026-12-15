Plan: port src/fluxdensity.rs and src/horizon.rs to Ada generic packages (Flux_Density, Horizon) in ada/src, same pattern as Chapman.
Add ada/tests/flux_horizon_tests.adb with fixture replay (f64 and f32, tolerance from the row) and ports of the Rust unit tests.
Register the suite in ada/tests/tests.ada. Why: owner decision D49, native Ada port.
- Read sources and the Chapman pattern; writing packages now.
