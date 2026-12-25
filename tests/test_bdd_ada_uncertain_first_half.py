"""Steps of features/ada_uncertain_first_half.feature.

Each test runs one scenario as plain pytest (no pytest-bdd here). The Ada scenarios build
ada/examples/example.gpr and run the program uncertain_first_half_main; they skip without gprbuild.
"""

import importlib.util
import os
import shutil
import subprocess
from pathlib import Path

import pytest

_SPEC = importlib.util.spec_from_file_location(
    "ada_uncertain_coverage", Path(__file__).with_name("test_bdd_ada_uncertain_coverage.py")
)
assert _SPEC is not None
assert _SPEC.loader is not None
_COVERAGE = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(_COVERAGE)
ROOT = _COVERAGE.ROOT
missing = _COVERAGE.missing

TABLE = ROOT / "tests" / "data" / "uncertain_reference.tsv"
# The first half (rounded up) of the 54 names missing at the start, in alphabetical order.
FIRST_HALF = [
    "ab_magnitude",
    "absolute_magnitude",
    "airmass_exponential",
    "airmass_plane_parallel",
    "airmass_spherical",
    "angstrom_exponent",
    "angular_size",
    "apparent_magnitude",
    "count_rate",
    "differential_refraction",
    "diffraction_limit",
    "distance_from_modulus",
    "distance_modulus",
    "exposure_time",
    "exposure_time_ccd",
    "extinction_from_optical_depth",
    "extra_atmospheric_magnitude",
    "flux_density_from_ab",
    "flux_density_from_st",
    "flux_lambda_from_nu",
    "flux_nu_from_lambda",
    "flux_ratio_from_magnitude",
    "focal_plane_angle",
    "focal_plane_offset",
    "hour_angle_at_zenith_distance",
    "limiting_source_rate",
    "limiting_source_rate_ccd",
]


def run_ada_program(program: str, tmp_path_factory: pytest.TempPathFactory) -> str:
    """Step: build the Ada programs and run one; shared by the first-half and remaining tests."""
    gprbuild = shutil.which("gprbuild")
    if gprbuild is None:
        pytest.skip("gprbuild is not installed")
    obj = tmp_path_factory.mktemp("ada_" + program)
    env = os.environ | {"RICEMATH_ADA_OBJ": str(obj)}
    build = subprocess.run(
        ["/gprbuild", "-P", "ada/examples/example.gpr", "-p", "-q"],  # literal argv
        executable=gprbuild,  # argv[0] is only a name
        cwd=ROOT,
        env=env,
        capture_output=True,
        text=True,
        check=False,
        timeout=50,
    )
    assert build.returncode == 0, build.stderr
    run = subprocess.run(
        ["/program", "tests/data/uncertain_reference.tsv"],  # literal argv
        executable=str(obj / "example" / program),  # argv[0] is only a name
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
        timeout=30,
    )
    assert run.returncode == 0, run.stdout
    return run.stdout


@pytest.fixture(scope="module")
def ada_output(tmp_path_factory: pytest.TempPathFactory) -> str:
    """Step: run the first-half program once for the scenarios below."""
    return run_ada_program("uncertain_first_half_main", tmp_path_factory)


def test_the_first_half_has_uncertainty_forms() -> None:
    """Scenario: The first half has uncertainty forms."""
    start = FIRST_HALF  # Given the list at the start of this task
    result = missing()  # When the coverage check runs after the change
    assert not set(start) & set(result)  # Then no first-half function is in its result


def test_new_forms_agree_with_the_reference_data(ada_output: str) -> None:
    """Scenario: New forms agree with the reference data."""
    assert TABLE.is_file()  # Given the reference data
    assert "FIRST HALF OK" in ada_output  # When the program runs, Then no FAIL line
    assert "FAIL" not in ada_output


def test_the_uncertain_value_has_the_bits_of_the_plain_value(ada_output: str) -> None:
    """Scenario: The uncertain value has the bits of the plain value."""
    assert "value bits" not in ada_output  # Then no bit failure


def test_correlated_seam_and_near_limit_cases_agree(ada_output: str) -> None:
    """Scenario: Correlated, seam and near-limit cases agree."""
    for what in ("correlated", "seam", "near_limit", "edge note"):
        assert what not in ada_output  # Then no failure line names these cases
    assert "FIRST HALF OK" in ada_output
