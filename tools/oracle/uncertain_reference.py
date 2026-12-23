"""Partial derivatives at 50 digits for the uncertain calls (mpmath).

Run: python3 -I tools/oracle/uncertain_reference.py > tests/data/uncertain_reference.tsv
The formulas are written from the mathematics of the functions (spec/*.yaml and the module docs),
not from the Rust derivatives. The derivative is taken by mpmath (numeric differentiation at 50
digits) for the closed forms; the exp integral of airmass_exponential differentiates under the
integral sign with its own closed-form partial derivatives of the height.
Columns: function, n, v0..v7, g0..g7 (empty cells are unused).
"""

import mpmath as mp

mp.mp.dps = 50
E = mp.e
F = {}


F["airmass_plane_parallel"] = lambda z: 1 / mp.cos(z)


F["airmass_spherical"] = lambda z, r: (
    mp.sqrt((r * mp.cos(z)) ** 2 + 2 * r + 1) - r * mp.cos(z)
)


F["observed_magnitude"] = lambda m, k, x: m + k * x


F["extra_atmospheric_magnitude"] = lambda m, k, x: m - k * x


F["transmission"] = lambda t, x: mp.exp(-t * x)


F["extinction_from_optical_depth"] = lambda t: mp.mpf(5) / 2 * mp.log10(E) * t


F["optical_depth_from_extinction"] = lambda k: mp.mpf(2) / 5 * mp.log(10) * k


F["optical_depth_power_law"] = lambda t0, w, w0, a: t0 * (w / w0) ** (-a)


F["angstrom_exponent"] = lambda t1, w1, t2, w2: mp.log(t1 / t2) / mp.log(w2 / w1)


F["rayleigh_optical_depth"] = lambda t0, w, w0, p, p0: t0 * (p / p0) * (w0 / w) ** 4


F["ab_magnitude"] = lambda f: mp.mpf("8.9") - mp.mpf(5) / 2 * mp.log10(f)


F["flux_density_from_ab"] = lambda m: 10 ** (mp.mpf(2) / 5 * (mp.mpf("8.9") - m))


F["st_magnitude"] = lambda f: -(mp.mpf(5) / 2 * mp.log10(f) + mp.mpf("21.1"))


F["flux_density_from_st"] = lambda m: 10 ** (-mp.mpf(2) / 5 * (m + mp.mpf("21.1")))


def airmass_exponential_grad(z: mp.mpf, r: mp.mpf) -> list[mp.mpf]:
    """Partial derivatives of airmass_exponential with respect to z and r."""
    c = mp.cos(z)
    cuts = [0, 1, 10, 100, mp.inf]

    def rho(s: mp.mpf) -> mp.mpf:
        return mp.sqrt(r * r + s * s + 2 * r * s * c)

    dr = mp.quad(lambda s: -mp.exp(-(rho(s) - r)) * ((r + s * c) / rho(s) - 1), cuts)
    dc = mp.quad(lambda s: -mp.exp(-(rho(s) - r)) * (r * s / rho(s)), cuts)
    return [dc * (-mp.sin(z)), dr]


F["surface_brightness"] = lambda m, a: m + mp.mpf("2.5") * mp.log10(a)


F["apparent_magnitude"] = lambda m, d: m + 5 * mp.log10(d) - 5


F["magnitude_error_from_snr"] = lambda s: mp.mpf("2.5") * mp.log10(E) / s


DOBSON = mp.mpf(20265) * 5 / ((mp.mpf(138) * 10000 + 649) * 27315) * mp.mpf(10) ** 22


F["ozone_column_from_dobson"] = lambda d: d * DOBSON


F["ozone_optical_depth"] = lambda sigma, d: sigma * d * DOBSON


F["ozone_extinction_magnitude"] = lambda tau, x: mp.mpf("2.5") * mp.log10(E) * tau * x


F["plate_scale"] = lambda f: 1 / f


F["angular_size"] = lambda s, f: 2 * mp.atan(s / (2 * f))


F["size_from_angle"] = lambda a, f: 2 * f * mp.tan(a / 2)


F["focal_plane_angle"] = mp.atan2


F["focal_plane_offset"] = lambda a, f: f * mp.tan(a)


AIRY = (
    mp.findroot(lambda x: mp.besselj(1, mp.pi * x), 1.22) * 1
)  # first zero of J1(pi x)


F["diffraction_limit"] = lambda w, d: mp.asin(AIRY * w / d)


F["refraction_from_apparent"] = lambda z, n: mp.asin(
    mp.sin(z) * (n * n - 1) / (n * mp.cos(z) + mp.sqrt(1 - n * n * mp.sin(z) ** 2))
)
F["refraction_from_true"] = lambda z, n: mp.asin(
    mp.sin(z) / n * (n * n - 1) / (mp.sqrt(n * n - 1 + mp.cos(z) ** 2) + mp.cos(z))
)
F["differential_refraction"] = lambda z, n1, n2: (
    mp.asin(mp.sin(z) / n1) - mp.asin(mp.sin(z) / n2)
)


POINTS = {
    "surface_brightness": [[21.0, 0.25], [-3.0, 4.0]],
    "apparent_magnitude": [[5.0, 100.0], [-1.0, 2.5]],
    "magnitude_error_from_snr": [[100.0], [3.0]],
    "ozone_column_from_dobson": [[300.0], [0.0]],
    "ozone_optical_depth": [[1e-21, 300.0], [2.5e-21, 120.0]],
    "ozone_extinction_magnitude": [[0.02, 1.5], [0.5, 3.0]],
    "plate_scale": [[1000.0], [0.05]],
    "angular_size": [[10.0, 1000.0], [0.0, 2.0]],
    "size_from_angle": [[0.01, 1000.0], [2.5, 3.0]],
    "focal_plane_angle": [[10.0, 1000.0], [-4.0, 2.0]],
    "focal_plane_offset": [[0.01, 1000.0], [-1.2, 3.0]],
    "diffraction_limit": [[5.5e-7, 0.1], [1e-6, 0.2]],
    "refraction_from_apparent": [[0.8, 1.0003], [0.5, 1.5], [0.3, 2.5]],
    "refraction_from_true": [[0.8, 1.0003], [1.2, 1.5], [0.3, 2.5]],
    "differential_refraction": [[0.8, 1.0003, 1.0004], [1.2, 1.5, 2.5]],
}


PART3 = POINTS.copy()

POINTS = {
    "airmass_plane_parallel": [[0.0], [0.5], [1.2], [1.5]],
    "airmass_spherical": [
        [0.0, 758.0],
        [0.5, 758.0],
        [1.3, 5.0],
        [1.5707963267948966, 758.0],
    ],
    "observed_magnitude": [[10.0, 0.2, 1.5], [-3.0, 0.05, 0.0]],
    "extra_atmospheric_magnitude": [[12.0, 0.3, 2.5], [0.0, -0.1, 1.0]],
    "transmission": [[0.2, 1.5], [0.0, 1.0], [1.0, 0.0]],
    "extinction_from_optical_depth": [[0.2], [-1.0]],
    "optical_depth_from_extinction": [[0.2], [-0.5]],
    "optical_depth_power_law": [[0.2, 450.0, 550.0, 1.3], [0.0, 400.0, 700.0, -0.5]],
    "angstrom_exponent": [[0.3, 450.0, 0.2, 550.0], [0.1, 500.0, 0.4, 900.0]],
    "rayleigh_optical_depth": [
        [0.1, 450.0, 550.0, 900.0, 1013.0],
        [0.0, 500.0, 550.0, 0.0, 1013.0],
    ],
    "ab_magnitude": [[3631.0], [1e-3]],
    "flux_density_from_ab": [[20.0], [-5.0]],
    "st_magnitude": [[3.6e-9], [1.0]],
    "flux_density_from_st": [[20.0], [0.0]],
}
POINTS.update(PART3)

F["refraction_tan_series"] = lambda z, a, b: mp.tan(z) * (a + b * mp.tan(z) ** 2)


def _shell(z: mp.mpf, n: mp.mpf, k: mp.mpf) -> mp.mpf:
    """Shell refraction from the two ray angles at the top and the bottom of the shell."""
    v = mp.sin(z) * k / (k + 1)
    return mp.asin(n * v) - mp.asin(v)


F["refraction_shell_from_apparent"] = _shell


def _shell_true(zt: mp.mpf, n: mp.mpf, k: mp.mpf) -> mp.mpf:
    """Refraction at a true zenith distance: solve za + R(za) = zt, return zt - za."""
    za = mp.findroot(
        lambda t: t + _shell(t, n, k) - zt,
        (mp.mpf(0), zt),
        solver="illinois",
        tol=mp.mpf(10) ** -60,
        maxsteps=500,
    )
    return zt - za


F["refraction_shell_from_true"] = _shell_true
F["dawes_limit"] = lambda d: 116 / d * mp.pi / (180 * 3600)
F["seeing_fwhm_fried"] = lambda w, r0: mp.mpf("0.98") * w / r0
F["seeing_fwhm_power"] = lambda f, w, w0: f * (w / w0) ** (-mp.mpf(1) / 5)
F["signal_to_noise"] = lambda s, b, d, r, p, t: s * t / mp.sqrt(
    s * t + p * ((b + d) * t + r * r)
)
F["exposure_time"] = lambda q, s, b, d, r, p: (
    q * q * (s + p * (b + d))
    + mp.sqrt((q * q * (s + p * (b + d))) ** 2 + 4 * s * s * q * q * p * r * r)
) / (2 * s * s)
F["limiting_source_rate"] = lambda q, t, b, d, r, p: (
    q * (q + mp.sqrt(q * q + 4 * p * ((b + d) * t + r * r))) / (2 * t)
)
F["signal_to_noise_ccd"] = lambda s, b, d, r, g, p, sp, t: F["signal_to_noise"](
    s, b, d, mp.sqrt(r * r + g * g), p * (1 + p / sp), t
)
F["exposure_time_ccd"] = lambda q, s, b, d, r, g, p, sp: F["exposure_time"](
    q, s, b, d, mp.sqrt(r * r + g * g), p * (1 + p / sp)
)
F["limiting_source_rate_ccd"] = lambda q, t, b, d, r, g, p, sp: F[
    "limiting_source_rate"
](q, t, b, d, mp.sqrt(r * r + g * g), p * (1 + p / sp))

PART4 = {
    "refraction_tan_series": [[0.5, 2.9e-4, -2.6e-7], [1.4, 1e-4, 0.0]],
    "refraction_shell_from_apparent": [
        [0.8, 1.000277, 800.0],
        [0.0, 1.5, 50.0],
        [1.2, 1.0, 800.0],
    ],
    "refraction_shell_from_true": [[0.8, 1.000277, 800.0], [1.0, 1.1, 50.0]],
    "dawes_limit": [[100.0], [4.5]],
    "seeing_fwhm_fried": [[5.5e-7, 0.1], [2.2e-6, 0.25]],
    "seeing_fwhm_power": [[4.8e-6, 700.0, 500.0], [1.0, 400.0, 900.0]],
    "signal_to_noise": [
        [100.0, 5.0, 0.1, 10.0, 25.0, 60.0],
        [0.0, 2.0, 0.5, 3.0, 9.0, 30.0],
    ],
    "exposure_time": [
        [10.0, 100.0, 5.0, 0.1, 10.0, 25.0],
        [5.0, 20.0, 1.0, 0.2, 4.0, 9.0],
    ],
    "limiting_source_rate": [
        [10.0, 60.0, 5.0, 0.1, 10.0, 25.0],
        [3.0, 300.0, 0.5, 0.05, 2.0, 16.0],
    ],
    "signal_to_noise_ccd": [
        [100.0, 5.0, 0.1, 10.0, 0.3, 25.0, 400.0, 60.0],
        [30.0, 2.0, 0.5, 3.0, 1.0, 9.0, 100.0, 30.0],
    ],
    "exposure_time_ccd": [
        [10.0, 100.0, 5.0, 0.1, 10.0, 0.3, 25.0, 400.0],
        [5.0, 20.0, 1.0, 0.2, 4.0, 1.0, 9.0, 100.0],
    ],
    "limiting_source_rate_ccd": [
        [10.0, 60.0, 5.0, 0.1, 10.0, 0.3, 25.0, 400.0],
        [3.0, 300.0, 0.5, 0.05, 2.0, 1.0, 16.0, 100.0],
    ],
}


POINTS.update(PART4)


def main() -> None:
    """Print the table."""
    print(
        "# function\tn\tv0..v7\tg0..g7; made by uncertain_reference.py (mpmath, 50 digits)"
    )
    for name, pts in POINTS.items():
        for p in pts:
            mpp = [mp.mpf(x) for x in p]
            g = [
                mp.diff(
                    lambda t, i=i, f=F[name], q=mpp: f(*q[:i], t, *q[i + 1 :]), mpp[i]
                )
                for i in range(len(p))
            ]
            pad = [""] * (8 - len(p))
            row = [
                name,
                str(len(p)),
                *[repr(x) for x in p],
                *pad,
                *[mp.nstr(x, 25) for x in g],
                *pad,
            ]
            print("\t".join(row))
    for z, r in [
        [0.0, 758.0],
        [0.5, 758.0],
        [1.3, 5.0],
        [1.5707963267948966, 758.0],
        [1.0, 0.01],
    ]:
        g = airmass_exponential_grad(mp.mpf(z), mp.mpf(r))
        row = [
            "airmass_exponential",
            "2",
            repr(z),
            repr(r),
            *[""] * 6,
            mp.nstr(g[0], 25),
            mp.nstr(g[1], 25),
            *[""] * 6,
        ]
        print("\t".join(row))


main()
