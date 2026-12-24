"""Steps of features/astroobs_matlab.feature.

Each test runs one scenario of the feature file as plain pytest (this project has no pytest-bdd):
the Octave tests of matlab/tests/test_measured.m run once against target/matlab. Without Octave or
the built MEX file the module is skipped.
"""

import re
import shutil
import subprocess
import time
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
MEX = ROOT / "target" / "matlab" / "ricemath_astroobs_mex.mex"
OCTAVE = shutil.which("octave-cli") or shutil.which("octave")
if not (OCTAVE and MEX.exists()):
    pytest.skip("Octave or the built MEX file is missing", allow_module_level=True)

SCRIPT = """
addpath('matlab/src', 'matlab/generated', 'target/matlab');
src = fileread('matlab/tests/test_measured.m');
names = regexp(src, '%!test\\n%! %% (Scenario: [^\\n]*)', 'tokens');
[passed, total] = test('matlab/tests/test_measured.m', 'quiet');
printf('TOTAL %d %d\\n', passed, total);
"""


@pytest.fixture(scope="module")
def outcome() -> tuple[int, int]:
    """Step: run the Octave measured tests once under a minute; no existing step does."""
    started = time.monotonic()
    run = subprocess.run(
        ["/octave", "--no-gui", "--eval", SCRIPT],  # literal argv; program is the which path
        cwd=ROOT,
        executable=str(OCTAVE),  # argv[0] is only a name
        capture_output=True,
        text=True,
        check=False,
        timeout=120,
    )
    assert time.monotonic() - started < 60
    found = re.search(r"TOTAL (\d+) (\d+)", run.stdout)
    assert found, run.stdout + run.stderr
    return int(found.group(1)), int(found.group(2))


def test_measured_scenarios_pass(outcome: tuple[int, int]) -> None:
    """Scenarios Preserve, Match, Reject, Warn, corner gradients, jumps and docs all pass."""
    passed, total = outcome
    assert total >= 8
    assert passed == total
