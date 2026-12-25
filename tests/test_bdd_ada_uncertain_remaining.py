"""Steps of features/ada_uncertain_remaining.feature.

Each test runs one scenario as plain pytest (no pytest-bdd here). The Ada scenarios build
ada/examples/example.gpr and run the program uncertain_remaining_main; they skip without gprbuild.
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
c_functions = _COVERAGE.c_functions
NOT_POSSIBLE = _COVERAGE.NOT_POSSIBLE

_FSPEC = importlib.util.spec_from_file_location(
    "ada_uncertain_first_half", Path(__file__).with_name("test_bdd_ada_uncertain_first_half.py")
)
assert _FSPEC is not None
assert _FSPEC.loader is not None
_FIRST = importlib.util.module_from_spec(_FSPEC)
_FSPEC.loader.exec_module(_FIRST)

TABLE = ROOT / "tests" / "data" / "uncertain_reference.tsv"


@pytest.fixture(scope="module")
def ada_output(tmp_path_factory: pytest.TempPathFactory) -> str:
    """Step: run the remaining-forms program once, with the helper of the first-half steps."""
    return _FIRST.run_ada_program("uncertain_remaining_main", tmp_path_factory)


def test_no_function_is_missing() -> None:
    """Scenario: No function is missing."""
    assert c_functions()  # Given the header and the finished ada/
    assert missing() == []  # When the check runs, Then the list is empty


def test_each_exception_has_a_reason() -> None:
    """Scenario: Each exception has a reason."""
    header_names = c_functions()  # Given the short list and the header
    for name, reason in NOT_POSSIBLE.items():  # When the test reads it
        assert name in header_names  # Then each entry is in the header
        assert reason.strip()
        assert reason.strip().lower() != "not written yet"


def test_remaining_forms_agree_with_the_reference_data(ada_output: str) -> None:
    """Scenario: Remaining forms agree with the reference data."""
    assert TABLE.is_file()  # Given the reference data
    assert "REMAINING OK" in ada_output  # When the program runs, Then no FAIL line
    assert "FAIL" not in ada_output


def test_the_uncertain_value_has_the_bits_of_the_plain_value(ada_output: str) -> None:
    """Scenario: The uncertain value has the bits of the plain value."""
    assert "value bits" not in ada_output  # Then no bit failure


def test_correlated_seam_and_near_limit_cases_agree(ada_output: str) -> None:
    """Scenario: Correlated, seam and near-limit cases agree."""
    for what in ("correlated", "seam note", "near_limit note", "no note inside"):
        assert what not in ada_output  # Then no failure line names these cases


def test_unavailable_output_is_kept(ada_output: str) -> None:
    """Scenario: Unavailable output is kept."""
    assert "unavailable" not in ada_output  # Then the program saw the exception
    assert "REMAINING OK" in ada_output
