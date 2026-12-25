"""Steps of features/ada_uncertain_gate.feature (plain pytest, no pytest-bdd here)."""

import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "tests" / "test_bdd_ada_uncertain_coverage.py"
GATE_COMMAND = "python3 -I tests/test_bdd_ada_uncertain_coverage.py"


def run_command(directory: str | None = None) -> subprocess.CompletedProcess[str]:
    """Step: run the command of the gate line, with an optional ada dir."""
    env = {"COVERAGE_ADA_DIR": directory} if directory else {}
    return subprocess.run(
        ["/python3", "-I", "tests/test_bdd_ada_uncertain_coverage.py"],  # as the gate
        executable=sys.executable,  # argv[0] is only a name
        capture_output=True,
        text=True,
        check=False,
        cwd=ROOT,
        env=env,
    )


def test_the_gate_runs_the_coverage_test() -> None:
    """Scenario: The gate runs the coverage test."""
    gate = (ROOT / "tools" / "gate.sh").read_text()  # Given tools/gate.sh
    lines = gate.splitlines()  # When the test examines the steps
    assert GATE_COMMAND in lines  # Then the coverage test is a step on its own line
    assert "set -e" in gate or "set -euo pipefail" in gate  # and a failure stops the gate


def test_the_gate_command_fails_when_a_form_is_removed(tmp_path: Path) -> None:
    """Scenario: The gate command fails when a form is removed."""
    copy = tmp_path / "src"  # Given a temporary copy of ada/ with one form removed
    shutil.copytree(ROOT / "ada" / "src", copy)
    spec = copy / "ricemath_astro_obs-airmass.ads"
    marker = "function Airmass_Plane_Parallel\n     (Zenith : Unc.Measured"
    text = spec.read_text()
    assert marker in text
    spec.write_text(text.replace(marker, marker.replace("Parallel", "Parallel_Removed")))
    result = run_command(str(copy))  # When the gate command runs on the copy
    assert result.returncode != 0  # Then it exits with a code that is not 0
    assert "airmass_plane_parallel" in result.stdout + result.stderr  # and names the function


def test_the_gate_command_passes_on_the_full_library() -> None:
    """Scenario: The gate command passes on the full library."""
    result = run_command()  # Given the repository; When the command runs
    assert result.returncode == 0, result.stdout + result.stderr  # Then it exits 0
