# ASTROOBS-REFRACTION-PLANE-PARALLEL

The spec is already `status: implemented`, but `src/refraction.rs` is still the stub, so `check_specs` reports the functions do not exist and `tools/gate.sh` exits 1. I will write the four functions from the module doc (stable single-`asin` forms, `n - 1` kept exact), drop the planned-status lines, and leave `spec/refraction.yaml` and `tests/refraction.rs` as they are.

Next: implement the functions, then `cargo test --offline --test refraction`.
Wrote the four functions in `src/refraction.rs` with the product form of `sqrt(1 - v^2)` and an exact 0 when the sine is 0 or the index is 1. Next: replay tests, then clippy.
