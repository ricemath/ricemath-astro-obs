"""Steps of features/astroobs_r_uncertainty.feature.

Each test runs one scenario of the feature file as plain pytest (this project has no pytest-bdd):
the R tests of r/tests/testthat/test-uncertain.R run once in an R session with the package
installed from r/ against target/release. Without Rscript or the built C library the module is
skipped.
"""

import os
import shutil
import subprocess
import time
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
LIBDIR = ROOT / "target" / "release"

R_BIN = shutil.which("Rscript")
R_CMD = shutil.which("R")
HAVE_LIB = (LIBDIR / "libricemath_astro_obs_capi.so").exists()
if not (R_BIN and R_CMD and HAVE_LIB):
    pytest.skip("R or the built C library is missing", allow_module_level=True)

DETAILS: list[str] = []
SCRIPT = """
library(testthat)
library(ricemathastroobs, lib.loc = Sys.getenv("R_LIBS"))
raw <- test_file("r/tests/testthat/test-uncertain.R", reporter = "silent", stop_on_failure = FALSE)
for (t in raw) for (r in t$results) {
  if (!inherits(r, "expectation_success")) cat("DETAIL", t$test, conditionMessage(r), "\\n")
}
res <- as.data.frame(raw)
for (i in seq_len(nrow(res))) {
  cat(sprintf("RESULT\\t%s\\t%d\\t%s\\n", res$test[[i]], res$failed[[i]], res$error[[i]]))
}
"""


@pytest.fixture(scope="module")
def outcomes(tmp_path_factory: pytest.TempPathFactory) -> dict[str, tuple[int, bool]]:
    """Step: install the package and run the R tests once; no existing step does."""
    lib = tmp_path_factory.mktemp("rlib")
    install = subprocess.run(
        ["/R", "CMD", "INSTALL", "r"],  # literal argv; the library goes in through R_LIBS
        cwd=ROOT,
        env={**os.environ, "R_LIBS": str(lib)},
        executable=str(R_CMD),  # argv[0] is only a name; the program is the shutil.which path
        capture_output=True,
        text=True,
        check=False,
        timeout=300,
    )
    assert install.returncode == 0, install.stdout + install.stderr
    started = time.monotonic()
    run = subprocess.run(
        [
            "/Rscript",
            "-",
        ],
        input=SCRIPT,
        cwd=ROOT,
        env={**os.environ, "R_LIBS": str(lib)},
        executable=str(R_BIN),  # argv[0] is only a name; the program is the shutil.which path
        capture_output=True,
        text=True,
        check=False,
        timeout=120,
    )
    assert time.monotonic() - started < 60
    found: dict[str, tuple[int, bool]] = {}
    for line in run.stdout.splitlines():
        if line.startswith("RESULT\t"):
            fields = line.split("\t")
            found[fields[1]] = (int(fields[2]), fields[3] == "TRUE")
    assert found, run.stdout + run.stderr
    DETAILS.clear()
    DETAILS.extend(line for line in run.stdout.splitlines() if line.startswith("DETAIL"))
    return found


def passed(outcomes: dict[str, tuple[int, bool]], scenario: str) -> bool:
    """Step: a scenario passes when its R test has no failure and no error; no existing step."""
    failed, error = outcomes[scenario]
    return failed == 0 and not error


@pytest.mark.parametrize(
    "scenario",
    [
        "Plain R compatibility",
        "R reference propagation",
        "R preserves shared inputs",
        "R rejects invalid measurements",
        "R limits and corners",
        "R jump availability",
        "R batch boundaries",
    ],
)
def test_r_scenario(outcomes: dict[str, tuple[int, bool]], scenario: str) -> None:
    """Scenarios of the feature file that the R test file proves by name."""
    assert passed(outcomes, scenario), "\n".join(DETAILS)


def test_r_change_guardrails(outcomes: dict[str, tuple[int, bool]]) -> None:
    """Scenario R change guardrails: all R tests ran in under a minute (the fixture checks)."""
    assert len(outcomes) >= 7
