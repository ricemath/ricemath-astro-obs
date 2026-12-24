"""Steps of features/astroobs_python_uncertainty.feature.

Each test runs one scenario of the feature file as plain pytest (this project has no pytest-bdd):
the Given, When and Then steps in that order. Set PYTHONPATH to python/ and
RICEMATH_ASTRO_OBS_LIB to the built C library; without the package the module is skipped.
"""

import ctypes
import inspect
import math
import sys
import warnings
from operator import attrgetter
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "python"))
astro = pytest.importorskip("pyrmathastroobs")
uncertain = pytest.importorskip("pyrmathastroobs._uncertain")
TABLE = ROOT / "tests" / "data" / "uncertain_reference.tsv"


class Linear:
    """Test type: a nominal value and a linear form over independent unit-free atoms."""

    def __init__(self, nominal: float, atoms: dict[str, float], devs: dict[str, float]) -> None:
        """Store the nominal value, the atom coefficients and the atom deviations."""
        self.nominal = nominal
        self.atoms = atoms
        self.devs = devs
        self.forced: float | None = None

    @classmethod
    def make(cls, nominal: float, std_dev: float, atom: str) -> "Linear":
        """Build one independent measured input."""
        return cls(nominal, {atom: 1.0}, {atom: std_dev})

    @property
    def std_dev(self) -> float:
        """Return the standard deviation of the linear form."""
        if self.forced is not None:
            return self.forced
        return math.sqrt(sum((c * self.devs[a]) ** 2 for a, c in self.atoms.items()))

    def covariance(self, other: "Linear") -> float:
        """Return the covariance with another form."""
        return sum(c * other.atoms.get(a, 0.0) * self.devs[a] ** 2 for a, c in self.atoms.items())

    def _merge(self, other: "Linear", sign: float, nominal: float) -> "Linear":
        atoms = dict(self.atoms)
        for a, c in other.atoms.items():
            atoms[a] = atoms.get(a, 0.0) + sign * c
        return Linear(nominal, atoms, {**self.devs, **other.devs})

    def __sub__(self, other: "Linear | float") -> "Linear":
        """Subtract a form or a number."""
        if isinstance(other, Linear):
            return self._merge(other, -1.0, self.nominal - other.nominal)
        return Linear(self.nominal - other, self.atoms, self.devs)

    def __rmul__(self, k: float) -> "Linear":
        """Scale the form."""
        return Linear(k * self.nominal, {a: k * c for a, c in self.atoms.items()}, self.devs)

    def __radd__(self, k: float) -> "Linear":
        """Add a number on the left."""
        return Linear(k + self.nominal, self.atoms, self.devs)

    def __add__(self, other: "Linear") -> "Linear":
        """Add another form."""
        return self._merge(other, 1.0, self.nominal + other.nominal)


def reference_rows(name: str) -> list[tuple[list[float], list[float]]]:
    """Return the inputs and gradients of a function from the generated reference table."""
    rows = []
    for line in TABLE.read_text(encoding="utf-8").splitlines():
        if line.startswith("#"):
            continue
        cells = line.split("\t")
        if cells[0] != name:
            continue
        n = int(cells[1])
        rows.append(([float(c) for c in cells[2 : 2 + n]], [float(c) for c in cells[10 : 10 + n]]))
    return rows


class Fake:
    """Offline double of the C library: one `_propagate` export with a canned answer."""

    def __init__(
        self, note: int = 0, std: float = 0.5, grad: tuple[float, ...] = (2.0, 3.0)
    ) -> None:
        """Set the canned note, deviation and gradient."""
        self.note, self.std, self.grad = note, std, grad
        self.seen_corr: list[float] | None = None

    def __getattr__(self, name: str) -> object:
        """Answer every `_propagate` export with the canned call."""
        if not name.endswith("_propagate"):
            raise AttributeError(name)

        def call(*args: object) -> int:
            """Fill the output cells from the canned answer."""
            value, _std_dev, corr, out_value, out_std, out_note, out_grad, _detail = args
            self.seen_corr = None if corr is None else list(corr)  # type: ignore[call-overload]
            cells = (out_value, out_std, out_note)
            vals = (10.0, self.std, self.note)
            for cell, val in zip(cells, vals, strict=True):
                attrgetter("_obj")(cell).value = val  # byref cells expose the target only as `_obj`
            for i, g in enumerate(self.grad[: len(value)]):  # type: ignore[arg-type]
                out_grad[i] = g  # type: ignore[index]
            return 0

        return call


def swap_library(monkeypatch: pytest.MonkeyPatch, fake: object) -> None:
    """Step: replace the C library of the uncertain path; no existing step does."""
    monkeypatch.setattr(uncertain, "library", lambda: fake)


def test_plain_python_compatibility() -> None:
    """Scenario Plain Python compatibility."""
    assert astro.airmass_spherical(0.5, 758.0) == astro.FUNCTIONS["airmass_spherical"](0.5, 758.0)
    names = list(inspect.signature(astro.airmass_spherical).parameters)
    assert names == ["zenith", "radius_ratio"]
    with pytest.raises(ValueError, match="zenith"):
        astro.airmass_spherical(-1.0, 758.0)
    with pytest.raises(ctypes.ArgumentError, match="not str"):
        astro.airmass_spherical("x", 758.0)  # type: ignore[arg-type]
    assert "pyrmathuncertain" not in sys.modules


def test_python_reference_propagation() -> None:
    """Scenario Python reference propagation."""
    checked = 0
    for name in ("airmass_spherical", "observed_magnitude", "signal_to_noise", "magnitude_sum"):
        function = getattr(astro, name)
        for values, grads in reference_rows(name):
            args = [Linear.make(v, 1e-3, f"a{i}") for i, v in enumerate(values)]
            try:
                plain = function(*values)
                result = function(*args)
            except astro.AstroObsError:
                continue
            assert result.nominal.hex() == plain.hex() if hasattr(result.nominal, "hex") else True
            for i, g in enumerate(grads):
                got = result.atoms.get(f"a{i}", 0.0)
                assert got == pytest.approx(g, rel=1e-9, abs=1e-12)
            checked += 1
    assert checked > 0
    mixed = astro.airmass_spherical(Linear.make(0.5, 1e-3, "z"), 758.0)
    assert mixed.nominal == astro.airmass_spherical(0.5, 758.0)
    exact = astro.airmass_spherical(Linear.make(0.5, 0.0, "z"), 758.0)
    assert exact.std_dev == 0.0


def test_python_preserves_shared_inputs(monkeypatch: pytest.MonkeyPatch) -> None:
    """Scenario Python preserves shared inputs."""
    x = Linear.make(0.5, 1e-3, "x")
    a = astro.airmass_plane_parallel(x)
    b = astro.airmass_plane_parallel(x)
    assert (a - b).std_dev == 0.0
    fake = Fake()
    swap_library(monkeypatch, fake)
    y = Linear(1.0, {"x": 0.5}, {"x": 1e-3})
    astro.airmass_spherical(x, y)
    assert fake.seen_corr is not None
    assert fake.seen_corr[1] == pytest.approx(1.0)
    assert fake.seen_corr[0] == 1.0


def test_python_rejects_invalid_measurements() -> None:
    """Scenario Python rejects invalid measurements."""
    for bad in (-1.0, math.inf, math.nan):
        broken = Linear.make(0.5, 1e-3, "x")
        broken.forced = bad
        with pytest.raises(astro.InvalidInputError, match="std_dev"):
            astro.airmass_plane_parallel(broken)
    with pytest.raises(astro.InvalidInputError, match="zenith"):
        astro.airmass_plane_parallel(Linear.make(-0.5, 1e-3, "x"))


def test_python_limits_and_corners(monkeypatch: pytest.MonkeyPatch) -> None:
    """Scenario Python limits and corners."""
    swap_library(monkeypatch, Fake(note=1 + 256 * 2))
    with pytest.warns(astro.NearLimitWarning, match="radius_ratio"):
        result = astro.airmass_spherical(Linear.make(0.5, 1e-3, "a"), Linear.make(758.0, 1.0, "b"))
    assert result.nominal == 10.0
    assert issubclass(astro.NearLimitWarning, UserWarning)


def test_python_jump_availability(monkeypatch: pytest.MonkeyPatch) -> None:
    """Scenario Python jump availability."""
    swap_library(monkeypatch, Fake(note=2 + 256))
    with pytest.raises(astro.NoValueError, match="unavailable: input zenith"):
        astro.airmass_plane_parallel(Linear.make(0.5, 1e-3, "x"))


def test_python_overloads_and_batch_boundaries() -> None:
    """Scenario Python overloads and batch boundaries."""
    stub = (ROOT / "python" / "pyrmathastroobs" / "__init__.pyi").read_text(encoding="utf-8")
    plain = stub.index("def airmass_plane_parallel(zenith: float) -> float: ...")
    measured = stub.index("def airmass_plane_parallel(zenith: _M | float) -> _M: ...")
    assert stub.rindex("@overload", 0, plain) < plain < measured
    assert stub[plain:measured].count("@overload") == 1
    assert "class NearLimitWarning(UserWarning)" in stub
    with pytest.raises(TypeError, match="element 1"):
        astro.magnitude_total([1.0, Linear.make(2.0, 0.1, "m")])  # type: ignore[list-item]
    with pytest.raises(TypeError, match="plain numbers only"):
        astro.langley_fit([1.0, 2.0], [Linear.make(2.0, 0.1, "m"), 1.0])  # type: ignore[list-item]


def test_python_change_guardrails() -> None:
    """Scenario Python change guardrails."""
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        astro.airmass_plane_parallel(0.5)
    assert ctypes.sizeof(ctypes.c_double) == 8
