"""Settings of the C library through Python: config cases, the layer order and the old bits."""

import math
import os
import subprocess
from pathlib import Path

import pyrmathastroobs as package
import pytest
from pyrmathastroobs import InvalidInputError, Settings, load_env_file

ROOT = Path(__file__).resolve().parents[2]

GOOD = [
    (
        "astroobs:\n  dust_curve: calzetti00\n  dust_curve.r_v: 4.05\n  dust_curve.r_v_sd: 0.80\n"
        "  stellar_to_nebular: 0.44\n  stellar_to_nebular_sd: 0.03\n  velocity_convention: radio\n"
        "  air_index:\n    set: ciddor1996\n  ab_zero_point: 48.60\ncosmo:\n  parameters: x\n"
    ),
    "astroobs:\r\n  dawes_coefficient: '1.2e2'\r\n  velocity_convention: \"relativistic\"\r\n",
    "",
    "astroobs:\n  air_index: edlen1953\n  seeing_fried_factor: 0.9\n",
]

BAD = [
    ("astroobs:\n  no_such_key: 1\n", 2, "no_such_key"),
    ("astroobs:\n  ab_zero_point: abc\n", 2, "abc"),
    ("astroobs:\n  ab_zero_point: 70\n", 2, "70"),
    ("astroobs:\n  dust_curve: nothing\n", 2, "nothing"),
    ("astroobs:\n  ab_zero_point: 48.6\n  ab_zero_point: 48.7\n", 3, "ab_zero_point"),
    ("astroobs:\n  dawes_coefficient: 100\n  rayleigh_exponent: x\n", 3, "x"),
]


@pytest.mark.parametrize("text", GOOD)
def test_accepted_yaml_round_trips_through_the_written_text(
    text: str, tmp_path: Path
) -> None:
    """Given accepted text, when applied and written, then the text applied again is equal."""
    first = Settings()
    first.apply_yaml(text)
    first.validate()
    again = Settings()
    again.apply_yaml(first.yaml())
    assert again == first
    assert again.fingerprint() == first.fingerprint()
    path = tmp_path / "ricemath.yml"
    path.write_text(first.yaml(), encoding="utf-8")
    assert Settings.from_file(path) == first


@pytest.mark.parametrize(("text", "line", "snippet"), BAD)
def test_refused_yaml_gives_line_and_range_and_changes_nothing(
    text: str, line: int, snippet: str
) -> None:
    """Given refused text, when applied, then the error has the line and the byte range."""
    s = Settings()
    before = s.yaml()
    with pytest.raises(InvalidInputError) as caught:
        s.apply_yaml(text)
    error = caught.value
    assert error.line == line
    raw = text.encode()
    assert raw[error.start : error.end].decode() == snippet
    assert s.yaml() == before


def test_attributes_set_and_get_with_standard_deviation() -> None:
    """Given the defaults, when attributes are set, then get returns them and bad ones raise."""
    s = Settings()
    assert s.dust_curve == "ccm89_odonnell94"
    assert s.stellar_to_nebular == 0.44
    s.stellar_to_nebular = 0.5
    s.stellar_to_nebular_sd = 0.125
    s.dust_curve = "smc_bar_g03"
    s.set("dust_curve.r_v", 2.74)
    assert (s.stellar_to_nebular, s.stellar_to_nebular_sd, s.dust_curve) == (
        0.5,
        0.125,
        "smc_bar_g03",
    )
    with pytest.raises(InvalidInputError):
        s.ab_zero_point = 70.0
    assert s.ab_zero_point == 48.6
    with pytest.raises(TypeError):
        s.dust_curve = 1.0  # pyright: ignore[reportAttributeAccessIssue]
    description = s.describe()
    assert description["dust_curve"]["source"] == "program"
    assert description["ab_zero_point"]["source"] == "default"
    assert description["stellar_to_nebular"]["std_dev"] == 0.125
    assert description["ab_zero_point"]["citation"]
    assert description["ab_zero_point"]["unit"]


def test_env_text_env_var_and_env_file_do_not_touch_os_environ(tmp_path: Path) -> None:
    """Given .env text, when applied, then the settings change and os.environ does not."""
    before = dict(os.environ)
    s = Settings()
    assert s.apply_env_text("RICEMATH_ASTROOBS_AB_ZERO_POINT=48.5\nOTHER=1\n") == 1
    assert s.ab_zero_point == 48.5
    assert s.apply_env_var("RICEMATH_ASTROOBS_DAWES_COEFFICIENT", "117") is True
    assert s.apply_env_var("HOME", "117") is False
    assert s.dawes_coefficient == 117.0
    path = tmp_path / "x.env"
    path.write_text("RICEMATH_ASTROOBS_RAYLEIGH_EXPONENT=4.08\n", encoding="utf-8")
    load_env_file(path, s)
    assert s.rayleigh_exponent == 4.08
    assert s.describe()["rayleigh_exponent"]["source"] == "file"
    assert dict(os.environ) == before
    assert (
        Settings.from_env({"RICEMATH_ASTROOBS_ST_ZERO_POINT": "21.2"}).st_zero_point
        == 21.2
    )


def _fn(name: str, *args: float, **kwargs: Settings) -> float:
    """Call a function by name; the stubs do not list the settings argument."""
    return getattr(package, name)(*args, **kwargs)


def test_functions_without_settings_keep_their_bits() -> None:
    """Given the defaults, when called with and without settings=, then the bits are equal."""
    s = Settings()
    plain = _fn("dawes_limit", 100.0)
    assert math.copysign(1, plain) == 1
    assert _fn("dawes_limit", 100.0, settings=s) == plain
    assert _fn("ab_magnitude", 1e-26) == _fn("ab_magnitude", 1e-26, settings=s)
    assert _fn("dust_extinction_ratio", 0, 0.55, 3.1) == _fn(
        "dust_extinction_ratio", 0.55, settings=_curve("ccm89", 3.1)
    )
    assert _fn("air_refractivity", 0, 5500.0) == _fn(
        "air_refractivity", 5500.0, settings=_named("air_index", "ciddor1996")
    )


def _curve(name: str, r_v: float) -> Settings:
    s = Settings()
    s.dust_curve = name
    s.set("dust_curve.r_v", r_v)
    return s


def _named(key: str, name: str) -> Settings:
    s = Settings()
    s.set(key, name)
    return s


def test_settings_argument_changes_the_result_and_bad_arguments_raise() -> None:
    """Given changed settings, when passed as settings=, then the result differs."""
    s = Settings()
    s.dawes_coefficient = 117.0
    ratio = _fn("dawes_limit", 100.0, settings=s) / _fn(
        "dawes_limit", 100.0, settings=Settings()
    )
    assert round(ratio * 116.0, 9) == 117.0
    with pytest.raises(InvalidInputError):
        _fn("dawes_limit", -1.0, settings=s)
    with pytest.raises(TypeError):
        _fn("dust_extinction_ratio", 0, 0.55, 3.1, settings=s)


CODE = """
import pyrmathastroobs as p
from pyrmathastroobs import Settings
d = p.settings.describe()['dawes_coefficient']
print('import', p.settings.dawes_coefficient, d['source'])
p.settings.dawes_coefficient = 114.0
base = p.dawes_limit(100.0, settings=Settings())
r = round(p.dawes_limit(100.0) / base * 116.0, 6)
print('program', r, p.settings.describe()['dawes_coefficient']['source'])
a = Settings()
a.dawes_coefficient = 116.0
print('argument', round(p.dawes_limit(100.0, settings=a) / base * 116.0, 6))
"""


def _run(tmp: Path, env: dict[str, str]) -> list[str]:
    base = {
        k: v
        for k, v in os.environ.items()
        if not k.startswith(("RICEMATH_ASTROOBS_", "RICEMATH_CONFIG"))
    }
    result = subprocess.run(  # Fixed interpreter and code, with no shell.
        ["/usr/bin/env", "python3", "-"],
        input=CODE,
        cwd=tmp,
        env={**base, "PYTHONPATH": str(ROOT / "python"), **env},
        capture_output=True,
        text=True,
        check=True,
        timeout=30,
    )
    return result.stdout.splitlines()


def test_order_defaults_file_environment_program_argument_in_a_new_process(
    tmp_path: Path,
) -> None:
    """Given a file and a variable, when a new process starts, then the layers apply in order."""
    config = tmp_path / "config" / "other.yml"
    config.parent.mkdir()
    config.write_text(
        "astroobs:\n  dawes_coefficient: 110\n  rayleigh_exponent: 4.1\n",
        encoding="utf-8",
    )
    # A file with the default name in the working folder is never read.
    (tmp_path / "ricemath.yml").write_text(
        "astroobs:\n  dawes_coefficient: 90\n", encoding="utf-8"
    )
    steps = {
        "defaults": ({}, ["import 116.0 default"]),
        "file": ({"RICEMATH_CONFIG": str(config)}, ["import 110.0 file"]),
        "environment": (
            {
                "RICEMATH_CONFIG": str(config),
                "RICEMATH_ASTROOBS_DAWES_COEFFICIENT": "112",
            },
            ["import 112.0 environment"],
        ),
    }
    for name, (env, expected) in steps.items():
        lines = _run(tmp_path, env)
        assert lines[0] == expected[0], name
        assert lines[1] == "program 114.0 program", name
        assert lines[2] == "argument 116.0", name


def test_a_missing_or_bad_config_file_fails_the_import(tmp_path: Path) -> None:
    """Given a bad RICEMATH_CONFIG, when the package is imported, then the import fails."""
    missing = subprocess.run(  # Fixed interpreter and code, with no shell.
        ["/usr/bin/env", "python3", "-c", "import pyrmathastroobs"],
        cwd=tmp_path,
        env={
            **os.environ,
            "PYTHONPATH": str(ROOT / "python"),
            "RICEMATH_CONFIG": str(tmp_path / "no.yml"),
        },
        capture_output=True,
        text=True,
        check=False,
        timeout=30,
    )
    assert missing.returncode != 0
    assert "FileNotFoundError" in missing.stderr
