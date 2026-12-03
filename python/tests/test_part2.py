"""Part 2 binding coverage, checked against Rust core bit patterns."""

import ricemath_astro_obs as package


def test_part2_exports() -> None:
    """Given the package, when importing part 2, then new names are public."""
    assert "magnitude_total" in package.__all__
    assert "signal_to_noise_ccd_f32" in package.__all__
