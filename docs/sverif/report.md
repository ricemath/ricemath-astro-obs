SVERIF recheck 1, 2026-12-06, base 0d4180eaaf2948b971b602e73343e2d924e93638. Each ID in a grouped cell has the stated verdict; evidence is shared. Grade B: F1, F2 and F3 remain open; the merged fixes resolve parts of each finding. The configured gate recheck exited 0 with final line GATE GREEN.

| Statement IDs | Result | Evidence |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D1.12, D1.13, D1.14, D1.15, D1.16, D1.17, D1.18, D1.19 | yes | tests/sverif.rs dispatch compiles 53 spec functions in both lanes; check_specs: 14 specs, 53 implemented; module replay tests compile the original root and module APIs; src/float.rs sealed trait and constants; src/error.rs non-exhaustive enum and Display/Error impls; src/types.rs LineFit; src/lib.rs re-exports; unit tests conversions_constants_and_flags, types_are_plain_data, version_is_set; rg -n "todo!|unimplemented!|panic!" src/ returned no matches; check_specs reports all implemented; PLAN.md scope exclusions remain explicit. |
| D1.20 | SKIPPED | F1 recheck: `cargo public-api --version` reports no such command; the pinned oracle environment reports `astropy installed: False`. No versioned astronomy upstream copy is supplied in the permitted sources, and network access is prohibited. Root declarations remain the available inventory. |
| D1.21 | yes | Gate builds std, no_std host and thumb target; Cargo.toml/Cargo.lock retain libm only; src/lib.rs forbids unsafe; Float routes transcendental calls to libm. |
| D2.1, D2.2, D2.3, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.11, D2.12, D2.13, D2.14, D2.15, D2.16, D3.1, D3.2, D3.17 | SKIPPED | F1 recheck: fresh_f64/fresh_f32 pass route O for every group; 263 fresh S comparisons pass and 260 X values are admitted (details below), but later-function S/X coverage and external astronomy comparisons remain incomplete; original O/S/X fixtures and per-module replay tests remain available. This is not a yes for the complete statement; F1: fresh sampling covers interior and selected fixture-range ends, not every cancellation/regime neighborhood; S is now checked where the existing oracle exposes it; no external astronomy upstream comparison; F1: full cross-product of every input/special value and adjacent regime is unverified; adjacent_horizon_and_error_order, boundary_neighbors and error_kind_and_first_argument_name pass; these cover selected f64 boundaries and selected f32 errors, not the universal cross-product. |
| D3.3, D3.4, D3.5 | yes | tests/{airmass,chapman,refraction,shellrefraction}.rs replay both lanes and properties; tests/mutants_1_refraction_horizon.rs checks Snell threshold, tests/mutants_2_chapman_refraction.rs checks shell grazing and bisection stops. |
| D3.6, D3.7, D3.8, D3.9, D3.10 | SKIPPED | F1 recheck: the gate reruns tests/{extinction,magnitude,magsum,fluxdensity}.rs; error_kind_and_first_argument_name and boundary_neighbors also pass. Exhaustive subnormal outcomes and every ordered invalid combination remain unverified. MIN_POSITIVE in boundary_neighbors is the smallest normal, not the smallest subnormal. |
| D3.11, D3.12, D3.13, D3.14, D3.15, D3.16, D3.18, D4.1, D4.2, D4.3, D4.4, D4.5 | yes | tests/{snr,ccdeq,platescale,horizon,horizonrate,wavelaw}.rs replay error fixtures and singularities; adjacent_horizon_and_error_order exercises both Error variants and finite overflowing modulus; tests/airmass.rs rising_and_below_the_plane_parallel_airmass and horizon_and_f32_agrees; tests/chapman.rs horizon_is_near_the_chapman_asymptote, zenith_is_one, large_radius_ratio_tends_to_secant; tests/{refraction,shellrefraction}.rs inverse, symmetry, zero-index/zenith and curvature properties plus O fixture replay. |
| D4.6, D4.7 | SKIPPED | F1 recheck: transmission_and_regression_properties passes product/exp identities, selected monotonicity in depth, exact-line recovery, shift/scale and order invariance. It does not check monotonicity in airmass or either residual normal equation on noisy data; complete D4.6/D4.7 remain SKIPPED. |
| D4.8, D4.9, D4.10, D4.11, D4.12, D4.13, D4.14, D4.15, D4.16, D4.17, D4.18 | yes | tests/{magnitude,magsum,fluxdensity}.rs property functions exercise inverse pairs, equal-source brightening, two-source bit identity, flux scaling and density conversions; fresh O tests add distinct points; tests/{snr,ccdeq,platescale,horizon,horizonrate,wavelaw}.rs properties; ccdeq properties_f32/f64 compare original-equation limit bitwise; horizonrate central_differences verifies independent derivatives. |
| D4.19 | yes | F2 portion closed: every public function (53, in src/airmass.rs, chapman.rs, extinction.rs, fluxdensity.rs, horizon.rs, magnitude.rs, platescale.rs, refraction.rs, snr.rs) has a `# Precision and provenance` section; src/fluxdensity.rs ab_magnitude states that all operations run in the caller's type T and f32 is evaluated in f32. |
| D5.1, D5.2, D5.3, D5.4, D5.6 | yes | Read present C/wasm/Go/Go-cgo/ctypes replay surfaces early; later missing Go-cgo extension functions are pending binding work, not findings; absent pyo3/SIMD are not graded; capi/include header, wasm/js/astro-obs.js, Go TestEveryRustFunctionHasAGoFunction and Python test_every_function_covered inventories; fixture dispatch includes the 53 base core functions and both precisions. |
| D5.5, D5.11, D5.7, D5.8, D5.9, D5.10, D5.12 | SKIPPED | F1 recheck: the gate reruns present binding suites; Go cgo agreementFunctions/TestFixtureAgreement covers the original 39 functions in both lanes; later 14 are pending, not a missing-binding finding. Other bindings replay core bits; full per-binding O/X independence was not established; F1: capi/tests/{replay,mutants_1_blank_error,mutants_2_run,mutants_3_mutants_2,mutants_4_mutants_2,mutants_6_mutants_2,mutants_11_mutants_2}.rs check statuses/detail replacement; wasm/tests/replay.mjs and Python replay compare native outputs. PANIC/UNKNOWN_ERROR decoding is tested in C, but forced propagation of each category across all bindings is unverified; Go cgo lacks later slice/total cases. |
| D6.1, D6.2, D6.6 | SKIPPED | F1 recheck: check_fn_docs succeeds; all 53 numerical functions now have precision/provenance sections. Those sections do not establish every units/range/order/exclusion clause in Rust and binding docs. The complete semantic audit remains incomplete; no missing tool is claimed for this audit. |
| D6.3, D6.4 | yes | F2 portion closed: item-level `# Precision and provenance` sections state the f32 rule and a citation or no-text-read disclosure (Oke and Gunn, Chapman, Howell named as usual sources, not read, no locator); cargo test --doc compiles examples for Error (src/error.rs), LineFit (src/types.rs), Float::AIRY_FIRST_ZERO and JY_PER_FLAMBDA_A2 (src/float.rs) and VERSION (src/lib.rs). |
| D6.5 | no | F2 recheck: 60 doctests pass in default and no-default-features runs, including the new Error, LineFit, AIRY_FIRST_ZERO, JY_PER_FLAMBDA_A2 and VERSION examples. However, src/float.rs Float has no example, and ZERO, ONE, TWO, HALF, PI, FRAC_PI_2, LN_10, LOG10_E, NAN, EPSILON, MAX, MIN_POSITIVE and MANTISSA_DIGITS have none. Passing existing doctests does not prove the universal example inventory. |
| D7.1, D7.2 | yes | tools/check_fixtures.py: 4 files match MANIFEST; tools/oracle defining relations generate references independently; fresh generator imports oracle modules only, never Rust or bindings. No upstream source downloaded/read. |
| D7.3, D7.5 | SKIPPED | F1 recheck: module replay/property and replay_guard tests pass in the gate. Partial fresh S/X evidence is recorded below; no complete function/type/route/property crosswalk or per-property mutation audit has been completed. |
| D7.4 | no | F3 (B): src/airmass.rs:51 example asserts only is_err() for the horizon; this does not check Error kind/name as the universal statement requires. Common replay does check both. The merged error_kind_and_first_argument_name test passes, but four is_err-only checks also remain in tests/sverif.rs boundary_neighbors (lines 229, 233, 234, 236). |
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

Boundary and property additions (R2-2, tests/sverif.rs, both lanes via the f64 and f32 modules): `special_values_and_neighbors` checks, for transmission, magnitude_from_flux_ratio, the optical-depth/extinction/flux-ratio conversions, airmass_plane_parallel and plate_scale, the special values (±0, NaN, ±infinity, ±MIN_POSITIVE) and the adjacent floats of 0, 1 and pi/2, each with error kind and first argument name. `transmission_monotone_and_bounded` checks range [0,1], nonincreasing in both variables and agreement with exp(-tau X) in f64. `noisy_regression_normal_equations` checks both residual normal equations and permutation invariance on noisy data, and that a deliberately wrong slope is detected. Residual coverage limits: functions outside these six and langley_fit have no new special-value cases; subnormal and overflow outcomes of transmission and the conversions are not enumerated; the regression noise is a fixed small vector, not a random sweep; the bounds are condition-scaled constants (64 eps times data scale), not derived per-input bounds. Implementation, fixtures, oracle definitions and spec bounds are unchanged.

SVERIF: B 2026-12-06 0d4180eaaf2948b971b602e73343e2d924e93638
