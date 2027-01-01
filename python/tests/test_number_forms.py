"""Number dispatch preserves plain calls and checks exact integer inputs."""

# Catalogue examples are parsed as arithmetic data, never executed as Python code.
import ast
import csv
import inspect
import operator
import re
import struct
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

import pyrmathastroobs as astro
import pytest
from pyrmathastroobs._number_forms import _native_call, _Ratio
from pyrmathastroobs._number_forms_data import FORMS


def test_exact_result_is_fraction() -> None:
    """Exact catalogue methods return exact Python fractions."""
    assert astro.plate_scale(Fraction(2)) == Fraction(1, 2)
    assert isinstance(astro.plate_scale(2), Fraction)


def test_rounded_integer_does_not_lose_bits() -> None:
    """A rounded form refuses an integer outside exact double representation."""
    with pytest.raises((ValueError, OverflowError)):
        astro.distance_modulus(2**53 + 1)


def test_bool_is_refused() -> None:
    """Boolean values are never real arguments."""
    with pytest.raises(TypeError):
        astro.airmass_plane_parallel(zenith=False)


ROOT = Path(__file__).resolve().parents[2]
ROWS = list(
    csv.DictReader((ROOT / "docs/number-forms.tsv").read_text().splitlines(), delimiter="\t")
)
BOUND = [r for r in ROWS if r["function"] in FORMS and not r["function"].endswith("_with")]


def _scalar(value: Fraction | list[Fraction]) -> Fraction:
    if isinstance(value, Fraction):
        return value
    message = "expected a scalar catalogue value"
    raise TypeError(message)


def _value(node: ast.AST, names: dict[str, Fraction | list[Fraction]] | None = None) -> Fraction:
    if isinstance(node, ast.Name) and names is not None:
        return _scalar(names[node.id])
    if isinstance(node, ast.Constant):
        return Fraction(str(node.value))
    if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
        return -_value(node.operand, names)
    if isinstance(node, ast.BinOp):
        operation = {
            ast.Add: operator.add,
            ast.Sub: operator.sub,
            ast.Mult: operator.mul,
            ast.Div: operator.truediv,
        }[type(node.op)]
        return operation(_value(node.left, names), _value(node.right, names))
    message = f"unsupported catalogue expression: {ast.dump(node)}"
    raise ValueError(message)


def _example(row: dict[str, str]) -> list[Fraction | list[Fraction]]:
    text = row["example"].replace("_f64", "").replace("&[", "[")
    text = re.sub(r"\[([^;]+); (\d+)\]", lambda m: "[" + ",".join([m[1]] * int(m[2])) + "]", text)
    choices = {
        "&crate::dust::CCM89.into()": "0",
        "&crate::spectrum::AIR_CIDDOR_1996": "0",
        "&crate::spectrum::AIR_IUGG_1999": "3",
        "&crate::spectrum::AIR_EDLEN_1953": "2",
        "VelocityConvention::Radio": "0",
        "VelocityConvention::Optical": "1",
        "VelocityConvention::Relativistic": "2",
    }
    for old, new in choices.items():
        text = text.replace(old, new)
    expression = ast.parse("[" + text + "]", mode="eval").body
    assert isinstance(expression, ast.List)
    return [
        [_value(item) for item in node.elts] if isinstance(node, ast.List) else _value(node)
        for node in expression.elts
    ]


def _bits(value: float) -> bytes:
    return struct.pack("d", value)


@pytest.mark.parametrize("row", BOUND, ids=operator.itemgetter("function"))
def test_catalogue_forms(row: dict[str, str]) -> None:
    """Each bound form uses its catalogue example and matches the unchanged plain method."""
    name = row["function"]
    real, single, ratio, integer, exact = FORMS[name]
    function = getattr(astro, name)
    parameters = list(inspect.signature(function).parameters)
    args = _example(row)
    plain = [
        float(_scalar(v))
        if k in real
        else int(v)
        if isinstance(v, Fraction)
        else [float(x) for x in v]
        for k, v in zip(parameters, args, strict=True)
    ]
    expected = function(*plain)
    if ratio:
        actual = function(
            *[v if k in real else int(_scalar(v)) for k, v in zip(parameters, args, strict=True)]
        )
        if exact:
            assert isinstance(actual, Fraction)
            formula = ast.parse(row["formula"], mode="eval").body
            assert actual == _value(formula, dict(zip(parameters, args, strict=True)))
            assert float(actual) == pytest.approx(expected)
        else:
            assert _bits(actual) == _bits(expected)
        # Integral examples can leave the physical domain; compare the same error or result.
        ints = [int(_scalar(v)) for v in args]
        integral = [float(v) if k in real else v for k, v in zip(parameters, ints, strict=True)]
        try:
            expected_int = function(*integral)
        except (ValueError, ArithmeticError) as error:
            with pytest.raises(type(error)):
                function(*ints)
        else:
            actual_int = function(*ints)
            assert float(actual_int) == pytest.approx(expected_int)
        assert integer is not None
    if single:
        numpy = pytest.importorskip("numpy")
        singles = [
            numpy.float32(v)
            if k in real
            else int(v)
            if isinstance(v, Fraction)
            else [numpy.float32(x) for x in v]
            for k, v in zip(parameters, args, strict=True)
        ]
        actual = function(*singles)
        lane = getattr(astro, name + "_f32", None)
        if lane:
            reference = lane(*singles)
            if name == "langley_fit":
                assert _bits(actual.slope) == _bits(reference.slope)
                assert _bits(actual.intercept) == _bits(reference.intercept)
            else:
                assert _bits(actual) == _bits(reference)
        else:
            assert actual == pytest.approx(expected, rel=1e-5, abs=1e-6)


def test_catalogue_coverage() -> None:
    """Every catalogue form has dispatch metadata or a documented technical omission."""
    omissions = (ROOT / "docs/python-number-form-omissions.md").read_text()
    for row in ROWS:
        name = row["function"]
        if name not in FORMS:
            assert f"`{name}`" in omissions
            continue
        for column, index in (("f32", 1), ("ratio", 2), ("integer", 3)):
            if row[column] == "-":
                assert FORMS[name][index] is None
            else:
                assert FORMS[name][index] or f"`{name}`" in omissions
    result = subprocess.run(
        [sys.executable, "-I", "tools/gen_python_number_forms.py", "--check"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    assert result.returncode == 0, result.stdout + result.stderr


def test_mixed_inputs_and_boundaries() -> None:
    """Mixed forms preserve float results, reject precision loss, and check denominator/range."""
    assert _bits(astro.observed_magnitude(12, Fraction(1, 2), 2.0)) == _bits(13.0)
    with pytest.raises(ValueError, match=r".+"):
        astro.observed_magnitude(2**53 + 1, 0.5, 2.0)
    assert astro.plate_scale(2**53 + 1) == Fraction(1, 2**53 + 1)
    with pytest.raises(ZeroDivisionError):
        astro.plate_scale(Fraction(1, 0))
    with pytest.raises(ValueError, match=r".+"):
        _native_call("rm_astroobs_plate_scale_ratio", [_Ratio(1, 0)], exact=True, single=False)
    with pytest.raises(OverflowError):
        astro.plate_scale(2**64)
    with pytest.raises(TypeError):
        astro.magnitude_total([False])
    numpy = pytest.importorskip("numpy")
    with numpy.errstate(over="ignore"), pytest.raises(ValueError, match=r".+"):
        astro.plate_scale(numpy.float32(1e40))


def test_import_does_not_import_numpy() -> None:
    """The optional numpy dependency stays unloaded until the caller loads it."""
    code = "import sys; import pyrmathastroobs; assert 'numpy' not in sys.modules"
    subprocess.run(  # Run only the fixed import probe above.
        [sys.executable, "-"], input=code, text=True, check=True, timeout=10
    )


@pytest.mark.parametrize(
    "row",
    [r for r in ROWS if r["function"].endswith("_with")],
    ids=operator.itemgetter("function"),
)
def test_settings_forms(row: dict[str, str]) -> None:
    """Settings calls choose the same forms without adding another public name."""
    name = row["function"]
    function = getattr(astro, name.removesuffix("_with"))
    parsed = row | {"example": row["example"].replace("&Settings::DEFAULT, ", "")}
    args = _example(parsed)
    settings = astro.Settings()
    expected = function(*[float(_scalar(v)) for v in args], settings=settings)
    assert _bits(function(*args, settings=settings)) == _bits(expected)
    numpy = pytest.importorskip("numpy")
    single_args = [numpy.float32(v) for v in args]
    actual = function(*single_args, settings=settings)
    # Rounded f32 forms round the inputs and output, using the same settings block.
    rounded = function(*[float(v) for v in single_args], settings=settings)
    assert _bits(actual) == _bits(float(numpy.float32(rounded)))


def test_numpy_array_dispatch_and_checked_list_conversion() -> None:
    """Numpy arrays keep the existing f32 array ABI and exact integers are checked."""
    numpy = pytest.importorskip("numpy")
    values = numpy.array([12.0, 12.0, 12.0, 12.0], dtype=numpy.float32)
    assert _bits(astro.magnitude_total(values)) == _bits(astro.magnitude_total_f32(values))
    with pytest.raises(ValueError, match="representable"):
        astro.magnitude_total([2**53 + 1])


@pytest.mark.parametrize(
    "name", [n for n, form in FORMS.items() if form[2] and not form[4] and not n.endswith("_with")]
)
def test_each_rounded_form_rejects_large_integer(name: str) -> None:
    """Every rounded ratio checks a large integer before the physical domain checks."""
    row = next(r for r in ROWS if r["function"] == name)
    args = _example(row)
    parameters = list(inspect.signature(getattr(astro, name)).parameters)
    real = FORMS[name][0]
    inputs = [
        v if key in real else int(_scalar(v)) for key, v in zip(parameters, args, strict=True)
    ]
    inputs[next(i for i, key in enumerate(parameters) if key in real)] = 2**53 + 1
    with pytest.raises(astro.InvalidInputError):
        getattr(astro, name)(*inputs)


def test_explicit_f32_rejects_bool_and_keeps_its_signature() -> None:
    """Existing explicit f32 names keep their signature and refuse bool inputs."""
    with pytest.raises(TypeError):
        astro.plate_scale_f32(focal_length=True)
    original = inspect.unwrap(astro.plate_scale_f32)
    assert inspect.signature(astro.plate_scale_f32) == inspect.signature(original)
