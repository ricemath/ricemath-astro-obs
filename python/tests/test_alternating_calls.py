"""Alternating successful and failing calls: results and error details must not leak between calls."""

import pytest
import ricemath_astro_obs as package


def test_alternating_scalar_calls_replace_result_and_error() -> None:
    """Verify a failure never changes the next success, and each error carries its own detail."""
    good = package.airmass_plane_parallel(0.5)
    errors = []
    for _ in range(3):
        with pytest.raises(package.AstroObsError) as caught:
            package.airmass_plane_parallel(3.0)
        errors.append((caught.value.status, caught.value.name, caught.value.reason))
        assert package.airmass_plane_parallel(0.5) == good
    assert len(set(errors)) == 1
    assert errors[0][2]


def test_alternating_slice_calls_replace_result_and_error() -> None:
    """Verify slice calls give fresh results after a failure and reject invalid lengths."""
    first = package.magnitude_total([10.0, 12.0, 13.5])
    with pytest.raises(package.AstroObsError) as caught:
        package.magnitude_total([])
    assert caught.value.status != 0
    assert caught.value.kind_name
    second = package.magnitude_total([10.0, 12.0, 13.5])
    assert second == first
    other = package.magnitude_total([10.0, 10.0])
    assert other != first
    with pytest.raises(package.AstroObsError) as again:
        package.magnitude_total([])
    assert again.value.status == caught.value.status
    assert again.value.name == caught.value.name
    assert package.magnitude_total([10.0, 10.0]) == other


def test_mismatched_slice_lengths_are_rejected() -> None:
    """Verify unequal paired slices fail with an error, not a result."""
    with pytest.raises((package.AstroObsError, ValueError)):
        package.langley_fit([1.0, 2.0, 3.0], [1.0, 2.0])
    fit = package.langley_fit([1.0, 2.0, 3.0], [10.1, 10.2, 10.31])
    assert fit.slope == pytest.approx(0.105, abs=0.01)
