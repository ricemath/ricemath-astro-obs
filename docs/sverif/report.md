SVERIF recheck 1, 2026-12-06, base 0d4180eaaf2948b971b602e73343e2d924e93638. Each ID in a grouped cell has the stated verdict; evidence is shared. Grade B: F1, F2 and F3 remain open; the merged fixes resolve parts of each finding. The configured gate recheck exited 0 with final line GATE GREEN.

| Statement IDs | Result | Evidence |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D1.12, D1.13, D1.14, D1.15, D1.16, D1.17, D1.18, D1.19 | yes | tests/sverif.rs dispatch compiles 53 spec functions in both lanes; check_specs: 14 specs, 53 implemented; module replay tests compile the original root and module APIs; src/float.rs sealed trait and constants; src/error.rs non-exhaustive enum and Display/Error impls; src/types.rs LineFit; src/lib.rs re-exports; unit tests conversions_constants_and_flags, types_are_plain_data, version_is_set; rg -n "todo!|unimplemented!|panic!" src/ returned no matches; check_specs reports all implemented; PLAN.md scope exclusions remain explicit. |
| D1.20 | SKIPPED | Recheck 3: not checkable; no versioned upstream module listing is in the permitted sources and network access is not allowed. The `cargo public-api` and oracle-interpreter probes of this session were refused by the session permissions, so the earlier observations below stand unchanged. Earlier note: F1 recheck: `cargo public-api --version` reports no such command; the pinned oracle environment reports `astropy installed: False`. No versioned astronomy upstream copy is supplied in the permitted sources, and network access is prohibited. Root declarations remain the available inventory. R3-4 public-api part: `cargo public-api` is still absent; as a substitute, tests/doc_examples.rs every_spec_function_is_a_documented_public_item checks that the 53 spec functions are exactly the `pub fn` items of the nine function modules, each with an `# Errors` section, and readme_indexes_every_root_function_with_units checks the README index. The upstream comparison part stays SKIPPED. |
| D1.21 | yes | Gate builds std, no_std host and thumb target; Cargo.toml/Cargo.lock retain libm only; src/lib.rs forbids unsafe; Float routes transcendental calls to libm. |
| D2.1, D2.2, D2.3, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.11, D2.12, D2.13, D2.14, D2.15, D2.16, D3.2 | yes | Recheck 4: tests/sverif.rs fresh_f64 and fresh_f32 compare Rust with every admitted route X value (column x, 227 rows in tests/sverif/generated/fresh_points.tsv, `-` for a dropped or absent X, reasons in the crosswalk) and pass; crosswalk_names_every_function_type_and_route passes. `cargo test --offline --test sverif`: 26 passed, 0 ignored. |
| D3.1, D3.17 | SKIPPED | Recheck 4: non_finite_inputs_f64/f32 set every floating input and slice element of all 53 functions to NaN and both infinities and assert kind and first argument name; non_finite_check_fails_for_wrong_class shows a wrong class fails. Still open: signed zero, negative, subnormal, MIN_POSITIVE and signed MAX are covered only for the functions of special_values_and_neighbors and subnormal_and_overflow_outcomes, and not every named regime change has asserted neighbors. |
| D3.3, D3.4, D3.5 | yes | tests/{airmass,chapman,refraction,shellrefraction}.rs replay both lanes and properties; tests/mutants_1_refraction_horizon.rs checks Snell threshold, tests/mutants_2_chapman_refraction.rs checks shell grazing and bisection stops. |
| D3.6, D3.7, D3.8, D3.9, D3.10 | SKIPPED | Recheck 3: f64/f32 subnormal_and_overflow_outcomes (R3-2) now give explicit outcomes for transmission, magnitude_from_flux_ratio, flux_ratio_from_magnitude, extinction_from_optical_depth, optical_depth_from_extinction and plate_scale at four magnitudes per sign, and pass. Still unverified: observed/extra_atmospheric_magnitude finite extremes (D3.6), Langley close-spaced fresh abscissae and nonfinite last elements compared to O (D3.7), the typed 10^x overflow/underflow transitions of distance_from_modulus, magnitude_per_pixel and the other magnitude functions (D3.8), magnitude_total extremes against a scaled flux sum (D3.9), flux_density_from_ab/st overflow edges and extreme wavelengths (D3.10). Earlier note: F1 recheck: the gate reruns tests/{extinction,magnitude,magsum,fluxdensity}.rs; error_kind_and_first_argument_name and boundary_neighbors also pass. Exhaustive subnormal outcomes and every ordered invalid combination remain unverified. MIN_POSITIVE in boundary_neighbors is the smallest normal, not the smallest subnormal. |
| D3.11, D3.12, D3.13, D3.14, D3.15, D3.16, D3.18, D4.1, D4.2, D4.3, D4.4, D4.5 | yes | tests/{snr,ccdeq,platescale,horizon,horizonrate,wavelaw}.rs replay error fixtures and singularities; adjacent_horizon_and_error_order exercises both Error variants and finite overflowing modulus; tests/airmass.rs rising_and_below_the_plane_parallel_airmass and horizon_and_f32_agrees; tests/chapman.rs horizon_is_near_the_chapman_asymptote, zenith_is_one, large_radius_ratio_tends_to_secant; tests/{refraction,shellrefraction}.rs inverse, symmetry, zero-index/zenith and curvature properties plus O fixture replay. |
| D4.6, D4.7 | yes | Recheck 3: D4.6: transmission_and_regression_properties checks the product/exp identity and depth monotonicity, f64/f32 transmission_monotone_and_bounded checks [0,1] and nonincreasing in both variables, f64/f32 transmission_monotone_in_airmass_random_sweep checks 2000 ordered airmass pairs and fails exp(+tau X); the inverse pairs replay in tests/extinction.rs. D4.7: exact-line recovery and permutation invariance (transmission_and_regression_properties) and both residual normal equations within 8 eps kappa S on 200 noisy fixed-seed sets (f64/f32 noisy_regression_random_sweep, which rejects a slope + 0.1). `cargo test --offline --test sverif`: 22 passed, 0 ignored. Residual limits of R3-2 (sampled, not proved; Rust-precision sums, not 60-digit sums) stay listed below and do not reverse the statements. Earlier note: F1 recheck: transmission_and_regression_properties passes product/exp identities, selected monotonicity in depth, exact-line recovery, shift/scale and order invariance. It does not check monotonicity in airmass or either residual normal equation on noisy data; complete D4.6/D4.7 remain SKIPPED. |
| D4.8, D4.9, D4.10, D4.11, D4.12, D4.13, D4.14, D4.15, D4.16, D4.17, D4.18 | yes | tests/{magnitude,magsum,fluxdensity}.rs property functions exercise inverse pairs, equal-source brightening, two-source bit identity, flux scaling and density conversions; fresh O tests add distinct points; tests/{snr,ccdeq,platescale,horizon,horizonrate,wavelaw}.rs properties; ccdeq properties_f32/f64 compare original-equation limit bitwise; horizonrate central_differences verifies independent derivatives. |
| D4.19 | yes | F2 portion closed: every public function (53, in src/airmass.rs, chapman.rs, extinction.rs, fluxdensity.rs, horizon.rs, magnitude.rs, platescale.rs, refraction.rs, snr.rs) has a `# Precision and provenance` section; src/fluxdensity.rs ab_magnitude states that all operations run in the caller's type T and f32 is evaluated in f32. |
| D5.1, D5.2, D5.3, D5.4, D5.6 | yes | Read present C/wasm/Go/Go-cgo/ctypes replay surfaces early; later missing Go-cgo extension functions are pending binding work, not findings; absent pyo3/SIMD are not graded; capi/include header, wasm/js/astro-obs.js, Go TestEveryRustFunctionHasAGoFunction and Python test_every_function_covered inventories; fixture dispatch includes the 53 base core functions and both precisions. |
| D5.5, D5.11, D5.7, D5.8, D5.9, D5.10, D5.12 | yes | R3-3: each present binding now replays the fresh route O rows of tests/sverif/generated/fresh_points.tsv against abs(y-o) <= k*eps*scale in both lanes, with no call to the Rust core in the check: C capi/tests/fresh.rs (53 functions), wasm wasm/tests/replay.mjs (53 functions, 564 checks), Python ctypes python/tests/test_fresh_oracle.py (53 functions), Go go/cgo/fresh_test.go TestFreshOracleRows (pure Go 53 functions; Go-cgo the original 39). The same files call each function with a NaN first input, then alternate failure and success three times: status position 0, error kind and first input name are checked, repeated details are equal and a success replaces the detail (C: detail zeroed; Go-cgo: kind and name equal pure Go). Pending, not a finding: the 14 later Go-cgo functions (listed below). Unavailable route: no binding can force a core panic, so PANIC/UNKNOWN_ERROR propagation stays checked in C only; route X is not replayed per binding. |
| D6.1 | yes | R3-4 audit (section "R3-4 documentation semantic audit" below): all 53 public numerical functions state input and output units and the angle convention in their summary or `# Usage` text, matching the spec summary/formula fields (parsecs, Jy, erg s^-1 cm^-2 A^-1, angstrom, electrons per time unit, radius ratio R/H, rates per radian of westward hour angle). Binding docs give units in their function tables (docs/c-api.md:41, docs/go.md:107-111, docs/perl.md:54-63) or defer to the C/Rust units (docs/python.md:41, docs/matlab.md:63, docs/wasm.md:95). |
| D6.2 | no | R3-4 audit: every range, endpoint and NoValue clause of the Rust docs matches its spec `range_note` line; validation order in code is argument order for every function (tests/doc_examples.rs undocumented_order_functions_check_in_argument_order). Recheck 4: G1 is closed (14 doc comments state the order, e.g. src/airmass.rs:113; tests/doc_examples.rs passes, 17 passed). Open documentation gap G2 (langley_fit airmass sign against spec/extinction.yaml:17), listed below. |
| D6.6 | no | R3-4 audit: scope, exclusions and the present bindings are documented (README.md, docs/*.md). Open documentation gap G3: no item doc states its declared accuracy limit (k eps times condition scale) or the subnormal and near-NoValue cases that the seed fixtures omit; README.md:125 states only the report metric. |
| D6.3, D6.4 | yes | F2 portion closed: item-level `# Precision and provenance` sections state the f32 rule and a citation or no-text-read disclosure (Oke and Gunn, Chapman, Howell named as usual sources, not read, no locator); cargo test --doc compiles examples for Error (src/error.rs), LineFit (src/types.rs), Float::AIRY_FIRST_ZERO and JY_PER_FLAMBDA_A2 (src/float.rs) and VERSION (src/lib.rs). |
| D6.5 | yes | R2-4: Float (src/float.rs) and ZERO, ONE, TWO, HALF, PI, FRAC_PI_2, LN_10, LOG10_E, NAN, EPSILON, MAX, MIN_POSITIVE, MANTISSA_DIGITS now have doctests; tests/doc_examples.rs float_and_every_constant_have_doc_examples inventories them. Earlier note: | F2 recheck: 60 doctests pass in default and no-default-features runs, including the new Error, LineFit, AIRY_FIRST_ZERO, JY_PER_FLAMBDA_A2 and VERSION examples. However, src/float.rs Float has no example, and ZERO, ONE, TWO, HALF, PI, FRAC_PI_2, LN_10, LOG10_E, NAN, EPSILON, MAX, MIN_POSITIVE and MANTISSA_DIGITS have none. Passing existing doctests does not prove the universal example inventory. |
| D7.1, D7.2 | yes | tools/check_fixtures.py: 4 files match MANIFEST; tools/oracle defining relations generate references independently; fresh generator imports oracle modules only, never Rust or bindings. No upstream source downloaded/read. |
| D7.3 | yes | Recheck 3: the R3-1 oracle route crosswalk below has one line for each of the 53 functions, both types and both Langley components, naming route O, route S or the reason it is absent, and route X or the reason it is absent; the 3 dropped airmass_spherical X values are explicit. tests/sverif.rs crosswalk_names_every_function_type_and_route passes; P checks are in the module test files named by each spec validation.test. |
| D7.5 | SKIPPED | Recheck 4: no per-property mutation audit exists; only the airmass transmission and noisy normal equation tests have recorded wrong-result checks, and non_finite_check_fails_for_wrong_class covers the special-value check. |
| D7.4 | yes | Recheck 2: the four is_err-only checks in tests/sverif.rs boundary_neighbors now assert the Error kind and the argument name (ratio, zenith) through invalid_name; `cargo test --offline --test sverif`: 15 passed, 0 ignored. The airmass doctest asserts InvalidInput and zenith (R2-4). Superseded earlier notes: R2-4: the src/airmass.rs horizon doctest now asserts InvalidInput and name zenith (airmass portion closed); the four is_err-only checks in tests/sverif.rs remain. Earlier note: | F3 (B): src/airmass.rs:51 example asserts only is_err() for the horizon; this does not check Error kind/name as the universal statement requires. Common replay does check both. The merged error_kind_and_first_argument_name test passes, but four is_err-only checks also remain in tests/sverif.rs boundary_neighbors (lines 229, 233, 234, 236). |
| D7.6, D7.7 | yes | All unavailable/incomplete checks are grouped in F1; no ignored tests because no C/D/F finding. Fresh tests run below 5 seconds; protected implementation/oracle/fixture paths remain unchanged; no service or Petri changes. |
| D7.8 | yes | TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh exited 0; final line GATE GREEN. Rust std/no_std, C, Go, wasm, Perl, Python, MATLAB, Excel and XLL stages passed. |

F1 — open, B (incomplete verification). The merged validation row improves selected boundaries, error precedence and transmission/regression properties; all eight SVERIF tests pass. It does not complete the universal numerical, boundary, property, binding or semantic-documentation statements still marked SKIPPED above. No observed Rust numerical defect is established. The original blanket claim that fresh S was unavailable is superseded by this recheck.

F2 — open, B (documentation, partly resolved). Closed portions: D4.19 and D6.3/D6.4 have explicit caller-type precision and honest source/no-text-read sections on all 53 numerical functions. Item-by-item extraction counted 2 airmass, 1 Chapman, 9 extinction, 6 fluxdensity, 5 horizon, 12 magnitude, 6 platescale, 6 refraction and 6 SNR items. Error, LineFit and VERSION now have examples; two physical Float constants have examples and provenance disclosures. Remaining portion: D6.5 still fails the literal every-type/every-constant requirement because Float and the thirteen constants named above have no examples. No source text, locator or DOI was invented in this recheck.

F3 — open, B (assertion strength). The merged error-kind test passes, but the original airmass horizon example still uses only is_err(), as do four selected SVERIF boundary errors. The universal D7.4 assertion requirement therefore remains false. No numerical implementation change is authorized here.

Recheck commands and observations (2026-12-06):

- `nice -n 10 cargo test --offline --locked -j 2 --test sverif`: 8 passed, 0 failed, 0 ignored, 0.03 s. No ignore attribute existed to remove. `-- --ignored`: 0 tests, 8 filtered out. The three inherited B findings have no ignored failing numerical regression tests; none was removed or silently enabled. They concern incomplete evidence or documentation/assertion inventories, rather than a demonstrated C/D/F numerical failure.
- `python3 -I -c 'import mpmath'` fails with ModuleNotFoundError. The fallback oracle interpreter with `-I` imports mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1. Its `importlib.util.find_spec("astropy")` returns None. `cargo public-api --version` fails with no such command. No unavailable upstream/source comparison is counted as passing.
- Fresh oracle recheck imports tools/sverif/fresh_points.py via importlib, reads the existing generated table, converts input decimals through float to recover exact caller inputs, and evaluates at `mp.workdps(60)`. It calls `oracle(name, args, variant)` for O, `formulas.s_<name>` (selecting Langley slope/intercept), `gen_ccdeq.oracle(..., "s")` or `gen_wavelaw.rel(..., split=True)` for available S. It asserts `abs(S-O)/scale <= 1e-55` on each available row. Output: 309 O rows, 263 S rows; maximum S/O scaled discrepancy 7.5106868e-57. These are independently recomputed references; the existing fresh_f32/fresh_f64 tests compare Rust to the generated O table. No S value was obtained from Rust.
- This S dispatch has no counterpart for apparent_magnitude, magnitude_error_from_snr, magnitude_total, surface_brightness, zenith_distance_rate, parallactic_angle_rate, refraction_shell_from_apparent or refraction_shell_from_true (46 rows). Their existing O/property or vector/derivative routes are not a fresh S completeness claim.
- The same oracle-only recheck calls formulas.x_value, gen_ccdeq.oracle(..., "x") and gen_wavelaw.x_value for available X. Output: 260 admitted X rows, 3 dropped by the existing `abs(X-O) > 1e-6 scale` rule, 46 unavailable through this dispatch. Maximum scaled discrepancy including dropped values: 0.84198185. All three drops are airmass_spherical, at (zenith, radius_ratio) = (0.4201185703277588, 1.3623261054569021e18), (1.3931256532669067, 6.61889483540575e27), and (1.157692624518654, 2.7573494319533572e23); scaled discrepancies are respectively 0.84198185, 0.11417636 and 0.27463726. X is admitted for 45 functions. This does not assert Rust/X agreement on the newly computed X values: the generated table remains unchanged and its X cells are absent. Complete independent X replay remains follow-up work.
- `python3 -I tools/check_specs.py`: 14 specs, 53 functions, 53 implemented, all consistent. `python3 -I tools/check_fixtures.py`: 4 files match MANIFEST. `python3 -I tools/lint/check_fn_docs.py`: public function rustdoc sections: ok. These structural checks do not substitute for the semantic audit.
- The gate runs 60 Rust doctests successfully in both default and no-default-features modes, including the added shared-type/constant examples. Existing examples passing does not close the missing examples in D6.5.
- `TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" nice -n 10 bash tools/gate.sh` exited 0; final line `GATE GREEN`. All Rust/default/no_std, C, Go, wasm, Perl, Python, MATLAB, Excel and XLL stages passed. Binding evidence includes wasm and MATLAB 4467-row replay, Perl 5102 checks, Python 286 tests, Excel 43 tests and XLL 2238 f64 rows with zero differences and 53 registrations. This does not close the independent-route and universal error-category gaps in F1.
- Binding evidence inventory (R2-3). Tested surfaces: C (capi/tests/replay.rs and the mutants_* files: status and detail replacement), wasm (wasm/tests/replay.mjs: native-row replay plus alternating success/failure and empty-slice cases in both lanes), Go and Go-cgo (existing replay and agreement tests; the original 39 cgo functions only), Python ctypes (python/tests/test_replay.py error-name/position checks and python/tests/test_alternating_calls.py: alternating scalar and slice calls, repeated identical error details, empty and mismatched slice rejection; 3 tests pass under pytest in under 1 s). Pending, not tested: the 14 later Go-cgo functions and their slice/total cases. Unavailable route: no binding can force a core panic, so PANIC/UNKNOWN_ERROR propagation is checked only in C. The wasm additions were not executed on this machine (no wasm build run in this session); the gate runs them. D5.5 and D5.7–D5.12 stay SKIPPED: independent O/X evidence per binding is not established.
- Protected implementation, binding, spec, original oracle, fixture and common-helper paths are unchanged from the base. The generated fresh table and its generator are also unchanged. No new test, dependency, whole-board read, service action or Petri change is introduced.

Reproduce the fresh S evidence with the pinned oracle environment active (the command writes no files):

```sh
python -I - <<'PY_ORACLE'
import importlib.util
from pathlib import Path
spec = importlib.util.spec_from_file_location("fresh", "tools/sverif/fresh_points.py")
g = importlib.util.module_from_spec(spec)
spec.loader.exec_module(g)
checked = 0
worst = g.mp.mpf(0)
with g.mp.workdps(60):
    for line in Path("tests/sverif/generated/fresh_points.tsv").read_text().splitlines()[2:]:
        c = line.split("\t")
        name, part = c[:2]
        a = [g.mp.mpf(float(v)) for v in c[2:10] if v != "-"]
        f = getattr(g.fm, "s_" + name, None)
        if f:
            s = f(*a)
            s = s[part] if isinstance(s, dict) else s
        elif name.endswith("_ccd"):
            s = g.ccd.oracle(name.removesuffix("_ccd"), "s", *a)
        elif name in g.WAVE:
            s = g.wlaw.rel(name, *a, split=True)
        else:
            continue
        o = g.oracle(name, a, part)
        scale = g.mp.mpf(c[12])
        discrepancy = abs(s - o) / scale if scale else abs(s - o)
        assert discrepancy <= g.mp.mpf("1e-55"), name
        worst = max(worst, discrepancy)
        checked += 1
print("S rows:", checked, "max |S-O|/scale:", g.mp.nstr(worst, 8))
PY_ORACLE
```

Output: `S rows: 263 max |S-O|/scale: 7.5106868e-57`.

Oracle route crosswalk (fix R3-1, 2026-12-07). The table has one line for each function, variant and type of tests/sverif/generated/fresh_points.tsv (53 functions; langley_fit has a slope line and an intercept line). "Fresh rows" is the number of table rows that the lane runs: f64 runs all rows, f32 runs the rows of type `both`. Route O is the 60-digit value in column `o`. fresh_f64 and fresh_f32 compare Rust with it to the bound k * eps * scale. No expected value comes from Rust or from a binding: the generator imports only tools/oracle. Route S is the second 60-digit relation. The recheck-1 command above compares it with O to abs(S-O)/scale <= 1e-55 (263 rows, maximum 7.5106868e-57). Route X is the float64 numpy/scipy value of the recheck-1 X recomputation (260 rows admitted). The column `x` of the table stays `-`, so fresh_f64 and fresh_f32 do not compare Rust with X. Rust/X agreement comes from the original fixtures (tests/fixtures, tests/data). The 8 functions with `absent` cells give the 46 rows that have no fresh S or X. This row added no S route: tools/oracle has no independent defining relation for these 8 functions (the reason is in each line). The table comes from the fresh table and the oracle sources. This row did not compute S and X again, because the session had no interpreter with mpmath. tests/sverif.rs `crosswalk_names_every_function_type_and_route` checks that this table covers each function, variant and type of the fresh table.

| Function | Variant | Type | Fresh rows | Route O | Route S | Route X |
|---|---|---|---|---|---|---|
| ab_magnitude | - | f64 | 6 | formulas.o_ab_magnitude | formulas.s_ab_magnitude | formulas.x_value (X_FORMS) |
| ab_magnitude | - | f32 | 5 | formulas.o_ab_magnitude | formulas.s_ab_magnitude | formulas.x_value (X_FORMS) |
| absolute_magnitude | - | f64 | 6 | formulas.o_absolute_magnitude | formulas.s_absolute_magnitude | formulas.x_value (X_FORMS) |
| absolute_magnitude | - | f32 | 5 | formulas.o_absolute_magnitude | formulas.s_absolute_magnitude | formulas.x_value (X_FORMS) |
| airmass_exponential | - | f64 | 6 | formulas.o_airmass_exponential | formulas.s_airmass_exponential | formulas.x_value (X_FORMS) |
| airmass_exponential | - | f32 | 5 | formulas.o_airmass_exponential | formulas.s_airmass_exponential | formulas.x_value (X_FORMS) |
| airmass_plane_parallel | - | f64 | 6 | formulas.o_airmass_plane_parallel | formulas.s_airmass_plane_parallel | formulas.x_value (X_FORMS) |
| airmass_plane_parallel | - | f32 | 5 | formulas.o_airmass_plane_parallel | formulas.s_airmass_plane_parallel | formulas.x_value (X_FORMS) |
| airmass_spherical | - | f64 | 5 | formulas.o_airmass_spherical | formulas.s_airmass_spherical | formulas.x_value (X_FORMS); 3 of 5 dropped: abs(X-O) > 1e-6 scale (float64 cancellation at large radius ratio) |
| airmass_spherical | - | f32 | 4 | formulas.o_airmass_spherical | formulas.s_airmass_spherical | formulas.x_value (X_FORMS); 2 of 4 dropped: abs(X-O) > 1e-6 scale (float64 cancellation at large radius ratio) |
| angstrom_exponent | - | f64 | 6 | gen_wavelaw.rel(split=False) | gen_wavelaw.rel(split=True) | gen_wavelaw.x_value |
| angstrom_exponent | - | f32 | 5 | gen_wavelaw.rel(split=False) | gen_wavelaw.rel(split=True) | gen_wavelaw.x_value |
| angular_size | - | f64 | 6 | formulas.o_angular_size | formulas.s_angular_size | formulas.x_value (X_FORMS) |
| angular_size | - | f32 | 5 | formulas.o_angular_size | formulas.s_angular_size | formulas.x_value (X_FORMS) |
| apparent_magnitude | - | f64 | 6 | gen_magsum.oracle | absent: gen_magsum defines route O only (sums and differences of formulas.o_* relations); no second relation exists | absent: gen_magsum defines no route X and formulas.x_value has no X_FORMS entry |
| apparent_magnitude | - | f32 | 5 | gen_magsum.oracle | absent: gen_magsum defines route O only (sums and differences of formulas.o_* relations); no second relation exists | absent: gen_magsum defines no route X and formulas.x_value has no X_FORMS entry |
| count_rate | - | f64 | 5 | formulas.o_count_rate | formulas.s_count_rate | formulas.x_value (X_FORMS) |
| count_rate | - | f32 | 4 | formulas.o_count_rate | formulas.s_count_rate | formulas.x_value (X_FORMS) |
| differential_refraction | - | f64 | 6 | formulas.o_differential_refraction | formulas.s_differential_refraction | formulas.x_value (X_FORMS) |
| differential_refraction | - | f32 | 5 | formulas.o_differential_refraction | formulas.s_differential_refraction | formulas.x_value (X_FORMS) |
| diffraction_limit | - | f64 | 6 | formulas.o_diffraction_limit | formulas.s_diffraction_limit | formulas.x_value (X_FORMS) |
| diffraction_limit | - | f32 | 5 | formulas.o_diffraction_limit | formulas.s_diffraction_limit | formulas.x_value (X_FORMS) |
| distance_from_modulus | - | f64 | 5 | formulas.o_distance_from_modulus | formulas.s_distance_from_modulus | formulas.x_value (X_FORMS) |
| distance_from_modulus | - | f32 | 4 | formulas.o_distance_from_modulus | formulas.s_distance_from_modulus | formulas.x_value (X_FORMS) |
| distance_modulus | - | f64 | 6 | formulas.o_distance_modulus | formulas.s_distance_modulus | formulas.x_value (X_FORMS) |
| distance_modulus | - | f32 | 5 | formulas.o_distance_modulus | formulas.s_distance_modulus | formulas.x_value (X_FORMS) |
| exposure_time | - | f64 | 6 | formulas.o_exposure_time | formulas.s_exposure_time | formulas.x_value (X_FORMS) |
| exposure_time | - | f32 | 5 | formulas.o_exposure_time | formulas.s_exposure_time | formulas.x_value (X_FORMS) |
| exposure_time_ccd | - | f64 | 6 | gen_ccdeq.oracle("exposure_time", "o") | gen_ccdeq.oracle(..., "s") | gen_ccdeq.oracle(..., "x") |
| exposure_time_ccd | - | f32 | 5 | gen_ccdeq.oracle("exposure_time", "o") | gen_ccdeq.oracle(..., "s") | gen_ccdeq.oracle(..., "x") |
| extinction_from_optical_depth | - | f64 | 5 | formulas.o_extinction_from_optical_depth | formulas.s_extinction_from_optical_depth | formulas.x_value (X_FORMS) |
| extinction_from_optical_depth | - | f32 | 4 | formulas.o_extinction_from_optical_depth | formulas.s_extinction_from_optical_depth | formulas.x_value (X_FORMS) |
| extra_atmospheric_magnitude | - | f64 | 6 | formulas.o_extra_atmospheric_magnitude | formulas.s_extra_atmospheric_magnitude | formulas.x_value (X_FORMS) |
| extra_atmospheric_magnitude | - | f32 | 5 | formulas.o_extra_atmospheric_magnitude | formulas.s_extra_atmospheric_magnitude | formulas.x_value (X_FORMS) |
| flux_density_from_ab | - | f64 | 6 | formulas.o_flux_density_from_ab | formulas.s_flux_density_from_ab | formulas.x_value (X_FORMS) |
| flux_density_from_ab | - | f32 | 5 | formulas.o_flux_density_from_ab | formulas.s_flux_density_from_ab | formulas.x_value (X_FORMS) |
| flux_density_from_st | - | f64 | 6 | formulas.o_flux_density_from_st | formulas.s_flux_density_from_st | formulas.x_value (X_FORMS) |
| flux_density_from_st | - | f32 | 5 | formulas.o_flux_density_from_st | formulas.s_flux_density_from_st | formulas.x_value (X_FORMS) |
| flux_lambda_from_nu | - | f64 | 6 | formulas.o_flux_lambda_from_nu | formulas.s_flux_lambda_from_nu | formulas.x_value (X_FORMS) |
| flux_lambda_from_nu | - | f32 | 5 | formulas.o_flux_lambda_from_nu | formulas.s_flux_lambda_from_nu | formulas.x_value (X_FORMS) |
| flux_nu_from_lambda | - | f64 | 6 | formulas.o_flux_nu_from_lambda | formulas.s_flux_nu_from_lambda | formulas.x_value (X_FORMS) |
| flux_nu_from_lambda | - | f32 | 5 | formulas.o_flux_nu_from_lambda | formulas.s_flux_nu_from_lambda | formulas.x_value (X_FORMS) |
| flux_ratio_from_magnitude | - | f64 | 4 | formulas.o_flux_ratio_from_magnitude | formulas.s_flux_ratio_from_magnitude | formulas.x_value (X_FORMS) |
| flux_ratio_from_magnitude | - | f32 | 3 | formulas.o_flux_ratio_from_magnitude | formulas.s_flux_ratio_from_magnitude | formulas.x_value (X_FORMS) |
| focal_plane_angle | - | f64 | 6 | formulas.o_focal_plane_angle | formulas.s_focal_plane_angle | formulas.x_value (X_FORMS) |
| focal_plane_angle | - | f32 | 5 | formulas.o_focal_plane_angle | formulas.s_focal_plane_angle | formulas.x_value (X_FORMS) |
| focal_plane_offset | - | f64 | 6 | formulas.o_focal_plane_offset | formulas.s_focal_plane_offset | formulas.x_value (X_FORMS) |
| focal_plane_offset | - | f32 | 5 | formulas.o_focal_plane_offset | formulas.s_focal_plane_offset | formulas.x_value (X_FORMS) |
| hour_angle_at_zenith_distance | - | f64 | 6 | formulas.o_hour_angle_at_zenith_distance | formulas.s_hour_angle_at_zenith_distance | formulas.x_value (X_FORMS) |
| hour_angle_at_zenith_distance | - | f32 | 5 | formulas.o_hour_angle_at_zenith_distance | formulas.s_hour_angle_at_zenith_distance | formulas.x_value (X_FORMS) |
| limiting_source_rate | - | f64 | 6 | formulas.o_limiting_source_rate | formulas.s_limiting_source_rate | formulas.x_value (X_FORMS) |
| limiting_source_rate | - | f32 | 5 | formulas.o_limiting_source_rate | formulas.s_limiting_source_rate | formulas.x_value (X_FORMS) |
| limiting_source_rate_ccd | - | f64 | 6 | gen_ccdeq.oracle("limiting_source_rate", "o") | gen_ccdeq.oracle(..., "s") | gen_ccdeq.oracle(..., "x") |
| limiting_source_rate_ccd | - | f32 | 5 | gen_ccdeq.oracle("limiting_source_rate", "o") | gen_ccdeq.oracle(..., "s") | gen_ccdeq.oracle(..., "x") |
| magnitude_error_from_snr | - | f64 | 6 | gen_magsum.oracle | absent: gen_magsum defines route O only (sums and differences of formulas.o_* relations); no second relation exists | absent: gen_magsum defines no route X and formulas.x_value has no X_FORMS entry |
| magnitude_error_from_snr | - | f32 | 5 | gen_magsum.oracle | absent: gen_magsum defines route O only (sums and differences of formulas.o_* relations); no second relation exists | absent: gen_magsum defines no route X and formulas.x_value has no X_FORMS entry |
| magnitude_from_flux_ratio | - | f64 | 4 | formulas.o_magnitude_from_flux_ratio | formulas.s_magnitude_from_flux_ratio | formulas.x_value (X_FORMS) |
| magnitude_from_flux_ratio | - | f32 | 3 | formulas.o_magnitude_from_flux_ratio | formulas.s_magnitude_from_flux_ratio | formulas.x_value (X_FORMS) |
| magnitude_per_pixel | - | f64 | 6 | formulas.o_magnitude_per_pixel | formulas.s_magnitude_per_pixel | formulas.x_value (X_FORMS) |
| magnitude_per_pixel | - | f32 | 5 | formulas.o_magnitude_per_pixel | formulas.s_magnitude_per_pixel | formulas.x_value (X_FORMS) |
| magnitude_sum | - | f64 | 6 | formulas.o_magnitude_sum | formulas.s_magnitude_sum | formulas.x_value (X_FORMS) |
| magnitude_sum | - | f32 | 5 | formulas.o_magnitude_sum | formulas.s_magnitude_sum | formulas.x_value (X_FORMS) |
| magnitude_total | - | f64 | 6 | gen_magsum.oracle | absent: gen_magsum defines route O only (sums and differences of formulas.o_* relations); no second relation exists | absent: gen_magsum defines no route X and formulas.x_value has no X_FORMS entry |
| magnitude_total | - | f32 | 5 | gen_magsum.oracle | absent: gen_magsum defines route O only (sums and differences of formulas.o_* relations); no second relation exists | absent: gen_magsum defines no route X and formulas.x_value has no X_FORMS entry |
| observed_magnitude | - | f64 | 6 | formulas.o_observed_magnitude | formulas.s_observed_magnitude | formulas.x_value (X_FORMS) |
| observed_magnitude | - | f32 | 5 | formulas.o_observed_magnitude | formulas.s_observed_magnitude | formulas.x_value (X_FORMS) |
| optical_depth_from_extinction | - | f64 | 5 | formulas.o_optical_depth_from_extinction | formulas.s_optical_depth_from_extinction | formulas.x_value (X_FORMS) |
| optical_depth_from_extinction | - | f32 | 4 | formulas.o_optical_depth_from_extinction | formulas.s_optical_depth_from_extinction | formulas.x_value (X_FORMS) |
| optical_depth_power_law | - | f64 | 6 | gen_wavelaw.rel(split=False) | gen_wavelaw.rel(split=True) | gen_wavelaw.x_value |
| optical_depth_power_law | - | f32 | 5 | gen_wavelaw.rel(split=False) | gen_wavelaw.rel(split=True) | gen_wavelaw.x_value |
| parallactic_angle | - | f64 | 6 | formulas.o_parallactic_angle | formulas.s_parallactic_angle | formulas.x_value (X_FORMS) |
| parallactic_angle | - | f32 | 5 | formulas.o_parallactic_angle | formulas.s_parallactic_angle | formulas.x_value (X_FORMS) |
| parallactic_angle_rate | - | f64 | 6 | gen_horizonrate.oracle | absent: gen_horizonrate defines route O (chain rule) and a typed mirror of the method that only selects k; the mirror is not independent | absent: gen_horizonrate defines no route X and formulas.x_value has no X_FORMS entry |
| parallactic_angle_rate | - | f32 | 5 | gen_horizonrate.oracle | absent: gen_horizonrate defines route O (chain rule) and a typed mirror of the method that only selects k; the mirror is not independent | absent: gen_horizonrate defines no route X and formulas.x_value has no X_FORMS entry |
| plate_scale | - | f64 | 6 | formulas.o_plate_scale | formulas.s_plate_scale | formulas.x_value (X_FORMS) |
| plate_scale | - | f32 | 5 | formulas.o_plate_scale | formulas.s_plate_scale | formulas.x_value (X_FORMS) |
| rayleigh_optical_depth | - | f64 | 6 | gen_wavelaw.rel(split=False) | gen_wavelaw.rel(split=True) | gen_wavelaw.x_value |
| rayleigh_optical_depth | - | f32 | 5 | gen_wavelaw.rel(split=False) | gen_wavelaw.rel(split=True) | gen_wavelaw.x_value |
| refraction_from_apparent | - | f64 | 6 | formulas.o_refraction_from_apparent | formulas.s_refraction_from_apparent | formulas.x_value (X_FORMS) |
| refraction_from_apparent | - | f32 | 5 | formulas.o_refraction_from_apparent | formulas.s_refraction_from_apparent | formulas.x_value (X_FORMS) |
| refraction_from_true | - | f64 | 6 | formulas.o_refraction_from_true | formulas.s_refraction_from_true | formulas.x_value (X_FORMS) |
| refraction_from_true | - | f32 | 5 | formulas.o_refraction_from_true | formulas.s_refraction_from_true | formulas.x_value (X_FORMS) |
| refraction_shell_from_apparent | - | f64 | 5 | gen_shellrefraction.oracle | absent: gen_shellrefraction defines route O (bisection of the defining angles) only; no second 60-digit relation exists | absent here: gen_shellrefraction.vector_value is a route X, but formulas.x_value has no X_FORMS entry and fresh_points.py does not dispatch it; tests/data fixtures carry it |
| refraction_shell_from_apparent | - | f32 | 4 | gen_shellrefraction.oracle | absent: gen_shellrefraction defines route O (bisection of the defining angles) only; no second 60-digit relation exists | absent here: gen_shellrefraction.vector_value is a route X, but formulas.x_value has no X_FORMS entry and fresh_points.py does not dispatch it; tests/data fixtures carry it |
| refraction_shell_from_true | - | f64 | 5 | gen_shellrefraction.oracle | absent: gen_shellrefraction defines route O (bisection of the defining angles) only; no second 60-digit relation exists | absent here: gen_shellrefraction.vector_value is a route X, but formulas.x_value has no X_FORMS entry and fresh_points.py does not dispatch it; tests/data fixtures carry it |
| refraction_shell_from_true | - | f32 | 4 | gen_shellrefraction.oracle | absent: gen_shellrefraction defines route O (bisection of the defining angles) only; no second 60-digit relation exists | absent here: gen_shellrefraction.vector_value is a route X, but formulas.x_value has no X_FORMS entry and fresh_points.py does not dispatch it; tests/data fixtures carry it |
| refraction_tan_series | - | f64 | 6 | formulas.o_refraction_tan_series | formulas.s_refraction_tan_series | formulas.x_value (X_FORMS) |
| refraction_tan_series | - | f32 | 5 | formulas.o_refraction_tan_series | formulas.s_refraction_tan_series | formulas.x_value (X_FORMS) |
| signal_to_noise | - | f64 | 6 | formulas.o_signal_to_noise | formulas.s_signal_to_noise | formulas.x_value (X_FORMS) |
| signal_to_noise | - | f32 | 5 | formulas.o_signal_to_noise | formulas.s_signal_to_noise | formulas.x_value (X_FORMS) |
| signal_to_noise_ccd | - | f64 | 6 | gen_ccdeq.oracle("signal_to_noise", "o") | gen_ccdeq.oracle(..., "s") | gen_ccdeq.oracle(..., "x") |
| signal_to_noise_ccd | - | f32 | 5 | gen_ccdeq.oracle("signal_to_noise", "o") | gen_ccdeq.oracle(..., "s") | gen_ccdeq.oracle(..., "x") |
| size_from_angle | - | f64 | 6 | formulas.o_size_from_angle | formulas.s_size_from_angle | formulas.x_value (X_FORMS) |
| size_from_angle | - | f32 | 5 | formulas.o_size_from_angle | formulas.s_size_from_angle | formulas.x_value (X_FORMS) |
| st_magnitude | - | f64 | 6 | formulas.o_st_magnitude | formulas.s_st_magnitude | formulas.x_value (X_FORMS) |
| st_magnitude | - | f32 | 5 | formulas.o_st_magnitude | formulas.s_st_magnitude | formulas.x_value (X_FORMS) |
| surface_brightness | - | f64 | 6 | gen_magsum.oracle | absent: gen_magsum defines route O only (sums and differences of formulas.o_* relations); no second relation exists | absent: gen_magsum defines no route X and formulas.x_value has no X_FORMS entry |
| surface_brightness | - | f32 | 5 | gen_magsum.oracle | absent: gen_magsum defines route O only (sums and differences of formulas.o_* relations); no second relation exists | absent: gen_magsum defines no route X and formulas.x_value has no X_FORMS entry |
| transmission | - | f64 | 6 | formulas.o_transmission | formulas.s_transmission | formulas.x_value (X_FORMS) |
| transmission | - | f32 | 5 | formulas.o_transmission | formulas.s_transmission | formulas.x_value (X_FORMS) |
| zenith_distance | - | f64 | 6 | formulas.o_zenith_distance | formulas.s_zenith_distance | formulas.x_value (X_FORMS) |
| zenith_distance | - | f32 | 5 | formulas.o_zenith_distance | formulas.s_zenith_distance | formulas.x_value (X_FORMS) |
| zenith_distance_rate | - | f64 | 6 | gen_horizonrate.oracle | absent: gen_horizonrate defines route O (chain rule) and a typed mirror of the method that only selects k; the mirror is not independent | absent: gen_horizonrate defines no route X and formulas.x_value has no X_FORMS entry |
| zenith_distance_rate | - | f32 | 5 | gen_horizonrate.oracle | absent: gen_horizonrate defines route O (chain rule) and a typed mirror of the method that only selects k; the mirror is not independent | absent: gen_horizonrate defines no route X and formulas.x_value has no X_FORMS entry |
| langley_fit | slope | f64 | 4 | formulas.o_langley_fit[slope] | formulas.s_langley_fit[slope] | formulas.x_value (numpy.polyfit)[slope] |
| langley_fit | slope | f32 | 3 | formulas.o_langley_fit[slope] | formulas.s_langley_fit[slope] | formulas.x_value (numpy.polyfit)[slope] |
| langley_fit | intercept | f64 | 4 | formulas.o_langley_fit[intercept] | formulas.s_langley_fit[intercept] | formulas.x_value (numpy.polyfit)[intercept] |
| langley_fit | intercept | f32 | 3 | formulas.o_langley_fit[intercept] | formulas.s_langley_fit[intercept] | formulas.x_value (numpy.polyfit)[intercept] |

Boundary and property additions (R2-2, tests/sverif.rs, both lanes via the f64 and f32 modules): `special_values_and_neighbors` checks, for transmission, magnitude_from_flux_ratio, the optical-depth/extinction/flux-ratio conversions, airmass_plane_parallel and plate_scale, the special values (±0, NaN, ±infinity, ±MIN_POSITIVE) and the adjacent floats of 0, 1 and pi/2, each with error kind and first argument name. `transmission_monotone_and_bounded` checks range [0,1], nonincreasing in both variables and agreement with exp(-tau X) in f64. `noisy_regression_normal_equations` checks both residual normal equations and permutation invariance on noisy data, and that a deliberately wrong slope is detected. Residual coverage limits: functions outside these six and langley_fit have no new special-value cases; subnormal and overflow outcomes of transmission and the conversions are not enumerated; the regression noise is a fixed small vector, not a random sweep; the bounds are condition-scaled constants (64 eps times data scale), not derived per-input bounds. Implementation, fixtures, oracle definitions and spec bounds are unchanged.

Recheck 2 (2026-12-06, base c6153325242a8932122d5371b7e834bed9ee8ea6), after fix rows R2-1 to R2-4:

- F2 — closed. Evidence: D6.5 doctests for Float and the thirteen constants exist (R2-4) and tests/doc_examples.rs float_and_every_constant_have_doc_examples inventories them; D4.19, D6.3 and D6.4 closed in recheck 1.
- F3 — closed. Evidence: tests/sverif.rs boundary_neighbors no longer has an is_err-only check; the four former ones assert kind and name. `cargo test --offline --test sverif`: 15 passed, 0 failed, 0 ignored. The airmass doctest asserts kind and name.
- F1 — still open, B. No `#[ignore]` exists in tests/sverif.rs, so there is none to remove; no failing numerical test exists. Remaining SKIPPED statements: D1.20 (no `cargo public-api`, no astropy; unchanged), D2.x/D3.1/D3.2/D3.17 and D3.6 to D3.10 (no complete function/type/route crosswalk; subnormal and overflow outcomes not enumerated), D4.6/D4.7 (the R2-2 transmission and normal-equation tests exist, but the statement rows were not re-graded by a complete property audit), D5.5 and D5.7 to D5.12 (no per-binding independent O/X; PANIC/UNKNOWN_ERROR only in C; later 14 Go-cgo functions), D6.1/D6.2/D6.6 (semantic documentation audit not done), D7.3/D7.5 (no per-property mutation audit).
- Tools: `python3 -I -c 'import mpmath'` fails; the fallback interpreter with `-I` provides mpmath, numpy and scipy. astropy is still absent. The S/X recomputation of recheck 1 was not repeated; the generator and table are unchanged. No code is found wrong; no src/ line is changed.

Fix row R3-2 (2026-12-07; boundary and property part of F1: D3.6 to D3.10, D4.6, D4.7, D7.5). New tests in tests/sverif.rs, each in the f64 and f32 modules:

- `subnormal_and_overflow_outcomes`: for transmission, magnitude_from_flux_ratio, flux_ratio_from_magnitude, extinction_from_optical_depth, optical_depth_from_extinction and plate_scale, the smallest subnormal, the largest subnormal, MAX/2 and MAX (and their negatives where the domain allows) each have an explicit outcome: an exact value by bits (transmission of a subnormal is 1, of an overflowing product is +0; flux_ratio_from_magnitude of a subnormal is 1, of +MAX is +0; both optical-depth conversions map the smallest subnormal to itself), a value within 8 eps of an f64 reference, a subnormal result (transmission and flux ratio at gradual underflow, plate_scale(MAX)), or an error with its kind and, for InvalidInput, the first argument name. Overflow gives NoValue: plate_scale(smallest subnormal), extinction_from_optical_depth(±MAX), flux_ratio_from_magnitude(-MAX/2 and -MAX). Deliberate wrong outcomes (Ok for an overflow, the wrong argument name, the smallest subnormal for +0) are rejected by the same classifier.
- `transmission_monotone_in_airmass_random_sweep`: 2000 points from a fixed-seed generator (tau in [0, 5], X in [1, 40], X + d with d in [0, 3]); T is nonincreasing in airmass. The deliberately wrong function exp(+tau X) fails the same predicate.
- `noisy_regression_random_sweep`: 200 fixed-seed noisy data sets (6 to 20 points, uniform noise ±0.05); both residual normal equations sum(r) = 0 and sum(r x) = 0 hold within 8 eps kappa S, with kappa = sum(x^2)/sum((x - mean)^2) and S = max(1, max|x|) sum(|y| + |a| + |b x|). The same check rejects each fit with its slope increased by 0.1.

`cargo test --offline --test sverif`: 21 passed, 0 failed, 0 ignored.

Residual limits (still open in F1):

- NoValue has no argument name, so an overflow error names its kind only.
- Subnormal and overflow outcomes are enumerated at four magnitudes per sign, not for every subnormal. airmass_plane_parallel and langley_fit have only the special values listed above (langley_fit: subnormal magnitudes give a finite fit; ±MAX magnitudes give NoValue; these are not asserted). The other functions have no subnormal or overflow cases.
- Monotonicity is checked in airmass for transmission only, by sampling, not by proof; ties count as nonincreasing.
- The normal-equation bound is an empirical condition-scaled bound, not a proved error bound. It is checked for 0.05 ≤ slope ≤ 0.6, 10 ≤ intercept ≤ 20 and airmass in [1, 6]. A slope error smaller than about 0.1 is not shown to be detected in f32.
- D7.5: there is no per-property mutation audit. Only the deliberate wrong results above are shown to fail.

R3-4 documentation semantic audit (2026-12-07, Rust doc comments of src/ and the binding docs, against spec/):

Method: for each of the 53 functions, the summary, `# Usage` and `# Errors` text was compared with the spec `range_note`, `summary` and `formula` lines; the validation calls in the code were read for order. Units, ranges, endpoints (type-rounded `T::FRAC_PI_2` and `T::PI`, half-open `[0, pi/2)` for airmass_plane_parallel and refraction_tan_series, `[0, pi)` for size_from_angle, `|angle| < pi/2` for focal_plane_offset, `(0, T::MAX/4]` for radius ratios) and NoValue outcomes match in every item. No mismatch of a stated value was found. The gaps are omissions:

| Gap | Items | Spec line | Doc | Status |
|---|---|---|---|---|
| G1 validation order not stated (D6.2) | airmass_spherical (src/airmass.rs:89), airmass_exponential (src/chapman.rs:79), zenith_distance (src/horizon.rs:105), parallactic_angle (src/horizon.rs:157), hour_angle_at_zenith_distance (src/horizon.rs:215), refraction_from_apparent (src/refraction.rs:84), refraction_from_true (src/refraction.rs:146), differential_refraction (src/refraction.rs:208), refraction_tan_series (src/refraction.rs:262), angular_size (src/platescale.rs:90), size_from_angle (src/platescale.rs:127), focal_plane_angle (src/platescale.rs:163), focal_plane_offset (src/platescale.rs:200), diffraction_limit (src/platescale.rs:243) | spec/airmass.yaml:13, spec/chapman.yaml:12, spec/horizon.yaml:14, spec/refraction.yaml:15, spec/platescale.yaml:17 (no order clause; spec/ccdeq.yaml:14 is the only spec with one) | `# Errors` names the possible arguments with "or" but not the order | repaired: each of the 14 `# Errors` sections now says the inputs are checked in argument order; proof: `cargo test --offline --doc` and `python3 tools/lint/check_fn_docs.py` pass, and tests/doc_examples.rs undocumented_order_functions_check_in_argument_order asserts the order |
| G2 langley_fit airmass sign (D6.2) | langley_fit (src/extinction.rs:228-230) | spec/extinction.yaml:17 says "airmass >= 0" for the module and gives no sign rule in the langley_fit clause | doc says airmass values "may have either sign" | open; the spec clause is ambiguous; the owner decides whether the spec or the doc changes |
| G3 accuracy limit not in item docs (D6.6) | all 53 functions (`# Precision and provenance` sections) | spec/ccdeq.yaml:21, spec/magsum.yaml:21, spec/shellrefraction.yaml:19, spec/wavelaw.yaml:21 (k = 32) and the fixture headers for the other specs | sections state the evaluation type and provenance only; no bound and no statement of subnormal or near-NoValue behaviour outside the fixtures | open, doc-only |
| G4 binding range text (D6.2) | C, Python, MATLAB, Perl, wasm, Go docs | all `range_note` lines | units and argument order are present; ranges and NoValue cases are deferred to the Rust docs (docs/c-api.md:48, docs/wasm.md:95, docs/go.md:115) and are not restated per function | accepted as deferral; no binding doc states a range that differs from spec/ |

Not changed: src/ doc comments (the packet scope lists no src/ path), tools/lint/check_fn_docs.py (passes unchanged). Tests added in tests/doc_examples.rs: undocumented_order_functions_check_in_argument_order, every_spec_function_is_a_documented_public_item.

Superseded grade line of recheck 2: `B 2026-12-06 c6153325242a8932122d5371b7e834bed9ee8ea6`.

## R3-3 binding oracle evidence (2026-12-07)

- Route O per binding: capi/tests/fresh.rs `fresh_rows_meet_route_o`, wasm/tests/replay.mjs (fresh block, run by the gate WebAssembly step), python/tests/test_fresh_oracle.py `test_fresh_rows_meet_route_o`, go/cgo/fresh_test.go `TestFreshOracleRows`. The f32 lane runs only rows with types `both`; the tolerance is the row's own k and scale with eps 2^-52 or 2^-23.
- Errors and alternation: capi/tests/fresh.rs `nan_first_input_alternates_with_success` (52 functions, Langley excluded), wasm fresh block (51 scalar functions), python/tests/test_fresh_oracle.py `test_nan_first_input_then_success` (51 scalar functions, both lanes), go/cgo/fresh_test.go `TestFreshAlternatingErrors` (39 cgo functions).
- Pending Go-cgo functions (binding work, not tested through cgo; their pure Go lanes pass the fresh O rows): optical_depth_power_law, angstrom_exponent, rayleigh_optical_depth, magnitude_total, surface_brightness, apparent_magnitude, magnitude_error_from_snr, zenith_distance_rate, parallactic_angle_rate, refraction_shell_from_apparent, refraction_shell_from_true, signal_to_noise_ccd, exposure_time_ccd, limiting_source_rate_ccd.
- Unavailable routes: a forced core panic (no binding input reaches one), and route X per binding (X is admitted against O in tests/sverif.rs only).

## Recheck 3 (2026-12-07, base 24f5cd6e27b23fcc00dee0d7dd7058c8700f6889)

After fix rows R3-1 (crosswalk), R3-2 (subnormal and property tests), R3-3 (binding oracle evidence) and R3-4 (documentation audit).

Commands and output:

- `grep -n ignore tests/sverif.rs`: no match. There is no `#[ignore]` to remove.
- `cargo test --offline --test sverif`: 22 passed, 0 failed, 0 ignored, 0 measured, 0 filtered out, finished in 0.02 s.
- The probes `cargo public-api --version` and the oracle interpreter import of mpmath, numpy, scipy and astropy were refused by the session permissions and were not run again. The S/X recomputation of recheck 1 was not repeated; tools/sverif/fresh_points.py and tests/sverif/generated/fresh_points.tsv are unchanged since R3-1.
- `bash tools/gate.sh` exited 0; last line `GATE GREEN`. It ran with the default temporary and cache folders, because the session permissions refused the run-local form.

Statements re-graded in this recheck:

- Closed (yes): D4.6, D4.7 (R3-2 tests, see the statement table), D7.3 (R3-1 crosswalk and its test), D5.5 and D5.7 to D5.12 (R3-3, already yes in the table), D6.1 (R3-4, already yes).
- Still SKIPPED: D1.20 (no versioned upstream listing; not checkable here), D2.1 to D2.16, D3.1, D3.2, D3.17 (route X not replayed against Rust; no complete special-value cross-product or regime-neighbor inventory), D3.6 to D3.10 (subnormal and overflow outcomes for six functions only), D7.5 (no per-property mutation audit).
- Still no: D6.2 (gaps G1 and G2), D6.6 (gap G3). G2 needs an owner decision on spec/extinction.yaml:17 against the langley_fit doc; a fix row may not choose.

Findings:

- F1 — still open, B (incomplete verification). The open statements above are evidence gaps, not observed defects: no test fails and no Rust result was found wrong, so no failing test is ignored and no code is changed. Follow-up rows R4-1 to R4-4 are in docs/sverif/followups.md. D1.20 has no follow-up row: it needs an owner-supplied, versioned upstream listing, so grade A is not reachable while D1.20 is SKIPPED.
- F2, F3 — closed in recheck 2; nothing changed since.

SVERIF: B 2026-12-07 24f5cd6e27b23fcc00dee0d7dd7058c8700f6889

## Recheck 4 (2027-01-01, base 054605fc52e93cf4e11535ded9f4e455de29216d)

Each result was run again in this session, not taken from the word `repaired`.

- `cargo test --offline --test sverif`: 26 passed, 0 failed, 0 ignored. It includes fresh_f64 and fresh_f32 with route X, non_finite_inputs_f64/f32 and non_finite_check_fails_for_wrong_class.
- `cargo test --offline --test doc_examples`: 17 passed, 0 failed, 1 ignored (print_readme_example_outputs, a helper that prints README output; it is not a failing test).
- `python3 -I -c 'import mpmath'` succeeds here, so the fallback interpreter was not needed.
- `python3 -I tools/sverif/fresh_points.py` without `--upstream-src` rewrites the header and the x column (upstream none); the committed table was restored and is unchanged. The route X table needs `--upstream-src`; this run has no upstream source, so the X column was replayed from the committed table only.
- Not run: the whole gate (`tools/gate.sh`); the factory runs it on the head.

Closed in this recheck: D2.1 to D2.16 and D3.2 (route X replay), G1 of D6.2.

Limits (no source that we may use): D1.20 needs a versioned upstream listing and keeps grade B; G2 needs an owner decision on spec/extinction.yaml:17 against the langley_fit doc.

Findings:

- F1 — open, B. Open statements: D1.20 (limit above), D3.1 and D3.17 (signed zero, negative, subnormal, extreme and regime-neighbor cases not complete), D3.6 to D3.10 (finite extremes and typed 10^x edges), D7.5 (mutation audit). They are evidence gaps, not observed defects.
- F2 — open, B. D6.2 (G2, owner decision) and D6.6 (G3, accuracy limit absent from item docs).
- F3 — closed in recheck 2; the airmass doctest test airmass_horizon_example_checks_kind_and_name still passes.

SVERIF: B 2027-01-01 054605fc52e93cf4e11535ded9f4e455de29216d
