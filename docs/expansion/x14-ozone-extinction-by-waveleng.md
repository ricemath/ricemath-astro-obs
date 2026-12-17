# X14: ozone extinction by wavelength

Status of the functions named by the task (checked on the head of this branch with a search of `src/`):

| Function | Status | Where / reason |
|---|---|---|
| Rayleigh extinction by wavelength | already present | `rayleigh_optical_depth` in `src/extinction.rs` (line 429) |
| Power-law extinction by wavelength | already present | `optical_depth_power_law` in `src/extinction.rs` (line 345); `angstrom_exponent` in `src/extinction.rs` (line 387) |
| Ozone extinction by wavelength | left out (not built in this task) | no function in `src/`; see below |

## Why ozone extinction is left out

1. `PLAN.md` (line 70) lists "extinction models by wavelength (Rayleigh, aerosol, ozone)" under
   "Later, not in 0.1". It is a later item, not a recorded decision that forbids it.
2. An ozone model needs absorption cross sections of O3 against wavelength (the Chappuis band, and
   the Huggins and Hartley bands at short wavelengths). These are tabulated data. The task requires
   "no data table whose licence is not clear", and `PROVENANCE.md` has no row for any such source.
3. `AGENTS.md` section 5 forbids writing a citation locator (equation, table, page) that was not read.
   This run is offline and no ozone paper or table was read, so any locator would be `missing` and
   every citation would be `read: none`.
4. The tests need independent reference values. `tools/oracle/` (the only generator of fixtures) has
   no ozone route, `tools/` and `tests/fixtures/` are outside this task's scope, and the fixture
   rule forbids typing a value by hand.

## What a later task needs

- A published ozone cross-section source (paper or table) whose licence is clear, added as a row in
  `PROVENANCE.md` first, and fetched into `docs/sources/`.
- An oracle route in `tools/oracle/formulas.py` and `gen_wavelaw.py` for the ozone optical depth
  (`tau = sigma(lambda) * column`), so the reference values come from the generator.
- Then a function `optical_depth_ozone<T: Float>(...) -> Result<T, Error>` in its own module, with a
  spec in `spec/`, and tests in `tests/`.

No public function was added in this task, so there are no new signatures to list.

For the C ABI (capi/) and wasm/TypeScript part of this item: nothing is built for ozone extinction by wavelength, so no C or wasm export was added.

Python part: the three built functions (`rayleigh_optical_depth`, `optical_depth_power_law`, `angstrom_exponent`) already have Python support in `python/` (pyo3 in `python/pyo3/src/functions.rs`, ctypes in `python/pyrmathastroobs/_native.py`, with their `_f32` forms). No Python code was added by this task, because `python/` is outside its scope. Ozone extinction has no Python function, for the reasons above.

Ada and Perl part: the three built functions already have Ada bindings (`ada/src/ricemath_astro_obs-extinction.ads`: `Optical_Depth_Power_Law`, `Angstrom_Exponent`, `Rayleigh_Optical_Depth`) and Perl bindings (`perl/lib/Math/RiceMath/AstroObs.pm`, with their `_f32` forms). No Ada or Perl code was added by this task. Ozone extinction has no Ada or Perl function, for the reasons above.

Go part (go/): the three built functions are already ported as `OpticalDepthPowerLaw`, `AngstromExponent` and `RayleighOpticalDepth` in `go/extinction.go`, and `go test ./...` passes. Ozone extinction has no Go function, for the same reasons as above.

## MATLAB/Octave and Excel status

The three built functions already have MATLAB/Octave support (`matlab/generated/+ricemath/+astroobs/`: `rayleigh_optical_depth.m`, `optical_depth_power_law.m`, `angstrom_exponent.m`) and Excel support (`excel/src/functions.ts`, `excel/generated/functions.json`, and the XLL list `excel-xll/src/udf_list.h`). This task added no code for them, because they are already present. Ozone extinction has no MATLAB, Excel or XLL function, for the reasons above.
