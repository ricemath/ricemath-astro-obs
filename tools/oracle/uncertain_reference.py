"""Partial derivatives at 50 digits for the uncertain calls (mpmath).

Run: python3 -I tools/oracle/uncertain_reference.py > tests/data/uncertain_reference.tsv
The formulas are written from the mathematics of the functions (spec/*.yaml and the module docs),
not from the Rust derivatives. The derivative is taken by mpmath (numeric differentiation at 50
digits) for the closed forms; the exp integral of airmass_exponential differentiates under the
integral sign with its own closed-form partial derivatives of the height.
Columns: function, n, v0..v4, g0..g4 (empty cells are unused).
"""

import mpmath as mp

mp.mp.dps = 50
E = mp.e


def airmass_plane_parallel(z: mp.mpf) -> mp.mpf:
    """Plain function airmass_plane_parallel in mpmath."""
    return 1 / mp.cos(z)


def airmass_spherical(z: mp.mpf, r: mp.mpf) -> mp.mpf:
    """Plain function airmass_spherical in mpmath."""
    c = mp.cos(z)
    return mp.sqrt((r * c) ** 2 + 2 * r + 1) - r * c


def observed_magnitude(m: mp.mpf, k: mp.mpf, x: mp.mpf) -> mp.mpf:
    """Plain function observed_magnitude in mpmath."""
    return m + k * x


def extra_atmospheric_magnitude(m: mp.mpf, k: mp.mpf, x: mp.mpf) -> mp.mpf:
    """Plain function extra_atmospheric_magnitude in mpmath."""
    return m - k * x


def transmission(t: mp.mpf, x: mp.mpf) -> mp.mpf:
    """Plain function transmission in mpmath."""
    return mp.exp(-t * x)


def extinction_from_optical_depth(t: mp.mpf) -> mp.mpf:
    """Plain function extinction_from_optical_depth in mpmath."""
    return mp.mpf(5) / 2 * mp.log10(E) * t


def optical_depth_from_extinction(k: mp.mpf) -> mp.mpf:
    """Plain function optical_depth_from_extinction in mpmath."""
    return mp.mpf(2) / 5 * mp.log(10) * k


def optical_depth_power_law(t0: mp.mpf, w: mp.mpf, w0: mp.mpf, a: mp.mpf) -> mp.mpf:
    """Plain function optical_depth_power_law in mpmath."""
    return t0 * (w / w0) ** (-a)


def angstrom_exponent(t1: mp.mpf, w1: mp.mpf, t2: mp.mpf, w2: mp.mpf) -> mp.mpf:
    """Plain function angstrom_exponent in mpmath."""
    return mp.log(t1 / t2) / mp.log(w2 / w1)


def rayleigh_optical_depth(t0: mp.mpf, w: mp.mpf, w0: mp.mpf, p: mp.mpf, p0: mp.mpf) -> mp.mpf:
    """Plain function rayleigh_optical_depth in mpmath."""
    return t0 * (p / p0) * (w0 / w) ** 4


def ab_magnitude(f: mp.mpf) -> mp.mpf:
    """Plain function ab_magnitude in mpmath."""
    return mp.mpf("8.9") - mp.mpf(5) / 2 * mp.log10(f)


def flux_density_from_ab(m: mp.mpf) -> mp.mpf:
    """Plain function flux_density_from_ab in mpmath."""
    return 10 ** (mp.mpf(2) / 5 * (mp.mpf("8.9") - m))


def st_magnitude(f: mp.mpf) -> mp.mpf:
    """Plain function st_magnitude in mpmath."""
    return -(mp.mpf(5) / 2 * mp.log10(f) + mp.mpf("21.1"))


def flux_density_from_st(m: mp.mpf) -> mp.mpf:
    """Plain function flux_density_from_st in mpmath."""
    return 10 ** (-mp.mpf(2) / 5 * (m + mp.mpf("21.1")))


def airmass_exponential_grad(z: mp.mpf, r: mp.mpf) -> list:
    """Partial derivatives of airmass_exponential with respect to z and r."""
    c, s_z = mp.cos(z), mp.sin(z)

    def rho(s: mp.mpf) -> mp.mpf:
        return mp.sqrt(r * r + s * s + 2 * r * s * c)

    def h(s: mp.mpf) -> mp.mpf:
        return rho(s) - r

    dr = mp.quad(lambda s: -mp.exp(-h(s)) * ((r + s * c) / rho(s) - 1), [0, 1, 10, 100, mp.inf])
    dc = mp.quad(lambda s: -mp.exp(-h(s)) * (r * s / rho(s)), [0, 1, 10, 100, mp.inf])
    return [dc * (-s_z), dr]


def surface_brightness(m: mp.mpf, a: mp.mpf) -> mp.mpf:
    """Magnitude plus 2.5 log10 of the pixel area."""
    return m + mp.mpf("2.5") * mp.log10(a)


def apparent_magnitude(m: mp.mpf, d: mp.mpf) -> mp.mpf:
    """Absolute magnitude plus the distance modulus 5 log10 d - 5."""
    return m + 5 * mp.log10(d) - 5


def magnitude_error_from_snr(s: mp.mpf) -> mp.mpf:
    """2.5 log10(e) / snr."""
    return mp.mpf("2.5") * mp.log10(E) / s


DOBSON = mp.mpf(20265) * 5 / ((mp.mpf(138) * 10000 + 649) * 27315) * mp.mpf(10) ** 22


def ozone_column_from_dobson(d: mp.mpf) -> mp.mpf:
    """Dobson units times the Dobson unit in molecules per square centimetre."""
    return d * DOBSON


def ozone_optical_depth(sigma: mp.mpf, d: mp.mpf) -> mp.mpf:
    """Cross section times the column."""
    return sigma * d * DOBSON


def ozone_extinction_magnitude(tau: mp.mpf, x: mp.mpf) -> mp.mpf:
    """2.5 log10(e) tau X."""
    return mp.mpf("2.5") * mp.log10(E) * tau * x


def plate_scale(f: mp.mpf) -> mp.mpf:
    """One over the focal length."""
    return 1 / f


def angular_size(s: mp.mpf, f: mp.mpf) -> mp.mpf:
    """2 atan(s / 2f)."""
    return 2 * mp.atan(s / (2 * f))


def size_from_angle(a: mp.mpf, f: mp.mpf) -> mp.mpf:
    """2 f tan(a / 2)."""
    return 2 * f * mp.tan(a / 2)


def focal_plane_angle(o: mp.mpf, f: mp.mpf) -> mp.mpf:
    """atan2(offset, f)."""
    return mp.atan2(o, f)


def focal_plane_offset(a: mp.mpf, f: mp.mpf) -> mp.mpf:
    """Return f tan a."""
    return f * mp.tan(a)


AIRY = mp.findroot(lambda x: mp.besselj(1, mp.pi * x), 1.22) * 1  # first zero of J1(pi x)


def diffraction_limit(w: mp.mpf, d: mp.mpf) -> mp.mpf:
    """asin(1.22 w / d), with the first zero of the Airy pattern."""
    return mp.asin(AIRY * w / d)


def refraction_from_apparent(z: mp.mpf, n: mp.mpf) -> mp.mpf:
    """asin(s (n^2 - 1) / (n c + sqrt(1 - n^2 s^2)))."""
    s, c = mp.sin(z), mp.cos(z)
    return mp.asin(s * (n * n - 1) / (n * c + mp.sqrt(1 - n * n * s * s)))


def refraction_from_true(z: mp.mpf, n: mp.mpf) -> mp.mpf:
    """asin(v (n^2 - 1) / (sqrt(n^2 - 1 + c^2) + c)) with v = s / n."""
    s, c = mp.sin(z), mp.cos(z)
    return mp.asin(s / n * (n * n - 1) / (mp.sqrt(n * n - 1 + c * c) + c))


def differential_refraction(z: mp.mpf, n1: mp.mpf, n2: mp.mpf) -> mp.mpf:
    """Return the difference of the two refraction angles asin(s / n1) - asin(s / n2)."""
    s = mp.sin(z)
    return mp.asin(s / n1) - mp.asin(s / n2)


POINTS = {
    surface_brightness: [[21.0, 0.25], [-3.0, 4.0]],
    apparent_magnitude: [[5.0, 100.0], [-1.0, 2.5]],
    magnitude_error_from_snr: [[100.0], [3.0]],
    ozone_column_from_dobson: [[300.0], [0.0]],
    ozone_optical_depth: [[1e-21, 300.0], [2.5e-21, 120.0]],
    ozone_extinction_magnitude: [[0.02, 1.5], [0.5, 3.0]],
    plate_scale: [[1000.0], [0.05]],
    angular_size: [[10.0, 1000.0], [0.0, 2.0]],
    size_from_angle: [[0.01, 1000.0], [2.5, 3.0]],
    focal_plane_angle: [[10.0, 1000.0], [-4.0, 2.0]],
    focal_plane_offset: [[0.01, 1000.0], [-1.2, 3.0]],
    diffraction_limit: [[5.5e-7, 0.1], [1e-6, 0.2]],
    refraction_from_apparent: [[0.8, 1.0003], [0.5, 1.5], [0.3, 2.5]],
    refraction_from_true: [[0.8, 1.0003], [1.2, 1.5], [0.3, 2.5]],
    differential_refraction: [[0.8, 1.0003, 1.0004], [1.2, 1.5, 2.5]],
}


PART3 = dict(POINTS)

POINTS = {
    airmass_plane_parallel: [[0.0], [0.5], [1.2], [1.5]],
    airmass_spherical: [[0.0, 758.0], [0.5, 758.0], [1.3, 5.0], [1.5707963267948966, 758.0]],
    observed_magnitude: [[10.0, 0.2, 1.5], [-3.0, 0.05, 0.0]],
    extra_atmospheric_magnitude: [[12.0, 0.3, 2.5], [0.0, -0.1, 1.0]],
    transmission: [[0.2, 1.5], [0.0, 1.0], [1.0, 0.0]],
    extinction_from_optical_depth: [[0.2], [-1.0]],
    optical_depth_from_extinction: [[0.2], [-0.5]],
    optical_depth_power_law: [[0.2, 450.0, 550.0, 1.3], [0.0, 400.0, 700.0, -0.5]],
    angstrom_exponent: [[0.3, 450.0, 0.2, 550.0], [0.1, 500.0, 0.4, 900.0]],
    rayleigh_optical_depth: [[0.1, 450.0, 550.0, 900.0, 1013.0], [0.0, 500.0, 550.0, 0.0, 1013.0]],
    ab_magnitude: [[3631.0], [1e-3]],
    flux_density_from_ab: [[20.0], [-5.0]],
    st_magnitude: [[3.6e-9], [1.0]],
    flux_density_from_st: [[20.0], [0.0]],
}
POINTS.update(PART3)


def fmt(x: mp.mpf) -> mp.mpf:
    """Plain function fmt in mpmath."""
    return mp.nstr(x, 25)


def main() -> None:
    """Print the table."""
    print("# function	n	v0..v4	g0..g4; made by uncertain_reference.py (mpmath, 50 digits)")
    for f, pts in POINTS.items():
        for p in pts:
            mpp = [mp.mpf(x) for x in p]
            g = []
            for i in range(len(p)):
                def one(t: mp.mpf, i: int = i, f: object = f, mpp: list = mpp) -> mp.mpf:
                    q = list(mpp)
                    q[i] = t
                    return f(*q)
                g.append(mp.diff(one, mpp[i]))
            pad = [""] * (5 - len(p))
            row = [f.__name__, str(len(p)), *[repr(x) for x in p], *pad, *[fmt(x) for x in g], *pad]
            print("\t".join(row))
    for z, r in [[0.0, 758.0], [0.5, 758.0], [1.3, 5.0], [1.5707963267948966, 758.0], [1.0, 0.01]]:
        g = airmass_exponential_grad(mp.mpf(z), mp.mpf(r))
        row = ["airmass_exponential", "2", repr(z), repr(r), "", "", "", fmt(g[0]), fmt(g[1])]
        row += ["", "", ""]
        print("\t".join(row))


main()
