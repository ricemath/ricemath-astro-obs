"""Number dispatch preserves plain calls and checks exact integer inputs."""

from fractions import Fraction

import pyrmathastroobs as astro
import pytest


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
        astro.airmass_plane_parallel(False)
