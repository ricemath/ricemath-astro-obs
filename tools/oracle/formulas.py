"""Reference definitions of ricemath-astro-obs: routes O, S and X.

Route O: the defining relation of each function in mpmath (a closed form, or for the airmass of
an exponential atmosphere the line integral along the straight ray), at the working precision of
the generator.
Route S: a second, independent mpmath calculation (another formula, a quadrature of another
integral, the root of the inverse relation, or the vector geometry of the sphere).
Route X: numpy or scipy in float64 of the textbook forms: a coarse check only.

No code of the crate is called. The fields of a struct result are returned as a dict.
"""

from __future__ import annotations

import math
from typing import TYPE_CHECKING

import mpmath as mp
import numpy as np
from scipy import integrate

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

mpf = mp.mpf
LINE_FIT = ["slope", "intercept"]
# The speed of light in angstrom per second (exact by the SI definition of the metre).
C_ANGSTROM = 299792458 * 10**10
# The AB and ST zero points: m_AB = -2.5 log10(f_nu / (erg s^-1 cm^-2 Hz^-1)) - 48.60, with
# 1 Jy = 1e-23 erg s^-1 cm^-2 Hz^-1, gives m_AB = 8.90 - 2.5 log10(f_nu / Jy);
# m_ST = -2.5 log10(f_lambda / (erg s^-1 cm^-2 A^-1)) - 21.10.
AB_JY = "8.90"
ST = "21.10"


class NoValueError(Exception):
    """The inputs are valid, but the function has no value there."""


def no_value() -> NoValueError:
    """Return the exception of a valid input without a value."""
    return NoValueError()


# Section: airmass.


def o_airmass_plane_parallel(z: mpf) -> mpf:
    """Route O: sec z."""
    return 1 / mp.cos(z)


def s_airmass_plane_parallel(z: mpf) -> mpf:
    """Route S: sqrt(1 + tan^2 z)."""
    return mp.sqrt(1 + mp.tan(z) ** 2)


def o_airmass_spherical(z: mpf, r: mpf) -> mpf:
    """Route O: the chord of a homogeneous shell of height 1 over a sphere of radius r.

    sqrt((r c)^2 + 2 r + 1) - r c, written as a quotient (no cancellation for a large r).
    """
    c = mp.cos(z)
    return (2 * r + 1) / (mp.sqrt((r * c) ** 2 + 2 * r + 1) + r * c)


def s_airmass_spherical(z: mpf, r: mpf) -> mpf:
    """Route S: the path length as the integral of d rho / cos(local zenith angle)."""
    b = r * mp.sin(z)

    def f(rho: mpf) -> mpf:
        return rho / mp.sqrt((rho - b) * (rho + b))

    return mp.quad(f, [r, r + mpf(1) / 2, r + 1])


def _sec_and_cos(z: mpf) -> tuple[mpf, mpf]:
    """Route O helper: cos z and sec z."""
    c = mp.cos(z)
    return c, 1 / c


def _sec_route_s(z: mpf) -> tuple[mpf, mpf]:
    """Route S helper: cos z as sin(pi/2 - z), a second evaluation of the same value."""
    c = mp.sin(mp.pi / 2 - z)
    return c, 1 / c


def _deg(z: mpf) -> mpf:
    """Degrees of an angle in radians."""
    return z * 180 / mp.pi


def o_airmass_young_irvine(z: mpf) -> mpf:
    """Route O: X = s (1 - 0.0012 (s^2 - 1)), s = sec z (Young and Irvine 1967)."""
    _, s = _sec_and_cos(z)
    return s * (1 - mpf("0.0012") * (s * s - 1))


def s_airmass_young_irvine(z: mpf) -> mpf:
    """Route S: the same equation with sec z from sin(pi/2 - z)."""
    _, s = _sec_route_s(z)
    return s * (1 - mpf("0.0012") * (s * s - 1))


def o_airmass_hardie(z: mpf) -> mpf:
    """Route O: X = s - 0.0018167 t - 0.002875 t^2 - 0.0008083 t^3, t = s - 1 (Hardie 1962)."""
    _, s = _sec_and_cos(z)
    t = s - 1
    return s - mpf("0.0018167") * t - mpf("0.002875") * t * t - mpf("0.0008083") * t**3


def s_airmass_hardie(z: mpf) -> mpf:
    """Route S: the same polynomial in t with sec z from sin(pi/2 - z)."""
    _, s = _sec_route_s(z)
    t = s - 1
    return s - mpf("0.0018167") * t - mpf("0.002875") * t * t - mpf("0.0008083") * t**3


def o_airmass_rozenberg(z: mpf) -> mpf:
    """Route O: X = 1 / (cos z + 0.025 exp(-11 cos z)) (Rozenberg 1966)."""
    c, _ = _sec_and_cos(z)
    return 1 / (c + mpf("0.025") * mp.exp(-11 * c))


def s_airmass_rozenberg(z: mpf) -> mpf:
    """Route S: the same relation with cos z from sin(pi/2 - z)."""
    c, _ = _sec_route_s(z)
    return 1 / (c + mpf("0.025") * mp.exp(-11 * c))


def o_airmass_kasten_young(z: mpf) -> mpf:
    """Route O: X = 1 / (cos z + 0.50572 (96.07995 - z_deg)^-1.6364) (Kasten and Young 1989)."""
    c, _ = _sec_and_cos(z)
    return 1 / (c + mpf("0.50572") * (mpf("96.07995") - _deg(z)) ** mpf("-1.6364"))


def s_airmass_kasten_young(z: mpf) -> mpf:
    """Route S: the same relation with cos z from sin(pi/2 - z)."""
    c, _ = _sec_route_s(z)
    return 1 / (c + mpf("0.50572") * (mpf("96.07995") - _deg(z)) ** mpf("-1.6364"))


def o_airmass_young(z: mpf) -> mpf:
    """Route O: the rational form in c = cos z (Young 1994)."""
    c, _ = _sec_and_cos(z)
    num = mpf("1.002432") * c**2 + mpf("0.148386") * c + mpf("0.0096467")
    den = c**3 + mpf("0.149864") * c**2 + mpf("0.0102963") * c + mpf("0.000303978")
    return num / den


def s_airmass_young(z: mpf) -> mpf:
    """Route S: the same rational form with c = cos z from sin(pi/2 - z)."""
    c, _ = _sec_route_s(z)
    num = mpf("1.002432") * c**2 + mpf("0.148386") * c + mpf("0.0096467")
    den = c**3 + mpf("0.149864") * c**2 + mpf("0.0102963") * c + mpf("0.000303978")
    return num / den


def o_airmass_pickering(z: mpf) -> mpf:
    """Route O: X = 1 / sin(h + 244 / (165 + 47 h^1.1)), h = 90 - z_deg, degrees (2002)."""
    h = 90 - _deg(z)
    return 1 / mp.sin(mp.radians(h + 244 / (165 + 47 * h**mpf("1.1"))))


def s_airmass_pickering(z: mpf) -> mpf:
    """Route S: 1/sin(a) as 1/cos(pi/2 - a) with the same argument a."""
    h = 90 - _deg(z)
    a = mp.radians(h + 244 / (165 + 47 * h**mpf("1.1")))
    return 1 / mp.cos(mp.pi / 2 - a)


def o_airmass_exponential(z: mpf, r: mpf) -> mpf:
    """Route O: the integral of exp(-height) along the straight ray, heights in scale heights."""
    c = mp.cos(z)

    def f(s: mpf) -> mpf:
        rise = s * (s + 2 * r * c) / (mp.sqrt(r * r + s * s + 2 * r * s * c) + r)
        return mp.exp(-rise)

    knots = [0, 1, 10, 100, 1000, 10000, mp.inf]
    width = mp.sqrt(r)
    if width > 1:
        knots = [*sorted({*knots[:-1], width, 4 * width, 16 * width}), mp.inf]
    return mp.quad(f, knots)


def s_airmass_exponential(z: mpf, r: mpf) -> mpf:
    """Route S: Chapman's finite integral over the angle at the centre of the sphere."""
    if z == 0:
        return mpf(1)
    sz = mp.sin(z)

    def f(lam: mpf) -> mpf:
        return mp.exp(r - r * sz / mp.sin(lam)) / (1 + mp.cos(lam))

    pts = [0, z / 2, z * (1 - mpf(1) / 10), z * (1 - mpf(1) / 100), z * (1 - mpf(1) / 1000)]
    pts += [z * (1 - mpf(10) ** -4), z]
    return 1 + r * sz * mp.quad(f, pts)


# Section: refraction (plane-parallel atmosphere, Snell's law).


def o_refraction_from_apparent(z: mpf, n: mpf) -> mpf:
    """Route O: asin(n sin z) - z."""
    u = n * mp.sin(z)
    if u > 1:
        raise no_value()
    return mp.asin(u) - z


def s_refraction_from_apparent(z: mpf, n: mpf) -> mpf:
    """Route S: the root R of sin(z + R) = n sin z, by bisection on [0, pi/2 - z]."""
    t = n * mp.sin(z)
    if t > 1:
        raise no_value()
    return bisect(lambda q: mp.sin(z + q) - t, mpf(0), mp.pi / 2 - z)


def o_refraction_from_true(z: mpf, n: mpf) -> mpf:
    """Route O: z - asin(sin z / n)."""
    return z - mp.asin(mp.sin(z) / n)


def s_refraction_from_true(z: mpf, n: mpf) -> mpf:
    """Route S: z minus the root a of n sin a = sin z, by bisection on [0, z]."""
    t = mp.sin(z)
    return z - bisect(lambda a: n * mp.sin(a) - t, mpf(0), z)


def o_differential_refraction(z: mpf, n1: mpf, n2: mpf) -> mpf:
    """Route O: asin(sin z / n1) - asin(sin z / n2)."""
    s = mp.sin(z)
    return mp.asin(s / n1) - mp.asin(s / n2)


def s_differential_refraction(z: mpf, n1: mpf, n2: mpf) -> mpf:
    """Route S: the difference of the two refractions of route S."""
    return s_refraction_from_true(z, n2) - s_refraction_from_true(z, n1)


def o_refraction_tan_series(z: mpf, a: mpf, b: mpf) -> mpf:
    """Route O: a tan z + b tan^3 z."""
    t = mp.tan(z)
    return a * t + b * t**3


def s_refraction_tan_series(z: mpf, a: mpf, b: mpf) -> mpf:
    """Route S: the same series from sin and cos: (a cos^2 z + b sin^2 z) sin z / cos^3 z."""
    s, c = mp.sin(z), mp.cos(z)
    return (a * c * c + b * s * s) * s / c**3


# Section: extinction.


def o_observed_magnitude(m: mpf, k: mpf, x: mpf) -> mpf:
    """Route O: m + k X."""
    return m + k * x


def s_observed_magnitude(m: mpf, k: mpf, x: mpf) -> mpf:
    """Route S: -2.5 log10 of the attenuated flux."""
    return -mpf(5) / 2 * mp.log10(mpf(10) ** (-m * 2 / 5) * mpf(10) ** (-k * x * 2 / 5))


def o_extra_atmospheric_magnitude(m: mpf, k: mpf, x: mpf) -> mpf:
    """Route O: m - k X."""
    return m - k * x


def s_extra_atmospheric_magnitude(m: mpf, k: mpf, x: mpf) -> mpf:
    """Route S: -2.5 log10 of the flux divided by the transmission."""
    return -mpf(5) / 2 * mp.log10(mpf(10) ** (-m * 2 / 5) / mpf(10) ** (-k * x * 2 / 5))


def o_transmission(tau: mpf, x: mpf) -> mpf:
    """Route O: exp(-tau X)."""
    return mp.exp(-tau * x)


def s_transmission(tau: mpf, x: mpf) -> mpf:
    """Route S: 10^(-0.4 k X) with k = 2.5 log10(e) tau."""
    k = mpf(5) / 2 * mp.log10(mp.e) * tau
    return mpf(10) ** (-k * x * 2 / 5)


def o_extinction_from_optical_depth(tau: mpf) -> mpf:
    """Route O: 2.5 tau / ln 10."""
    return mpf(5) / 2 * tau / mp.log(10)


def s_extinction_from_optical_depth(tau: mpf) -> mpf:
    """Route S: the magnitude change -2.5 log10(exp(-tau)) (series of log10 for a large tau)."""
    return mpf(5) / 2 * tau * mp.log10(mp.e)


def o_optical_depth_from_extinction(k: mpf) -> mpf:
    """Route O: 0.4 ln(10) k."""
    return 2 * mp.log(10) * k / 5


def s_optical_depth_from_extinction(k: mpf) -> mpf:
    """Route S: the root tau of 2.5 tau log10(e) = k."""
    return k / (mpf(5) / 2 * mp.log10(mp.e))


def line_fit_o(x: Sequence[mpf], y: Sequence[mpf]) -> dict:
    """Route O: the least-squares line y = intercept + slope x (two-pass sums)."""
    n = len(x)
    mx, my = mp.fsum(x) / n, mp.fsum(y) / n
    sxx = mp.fsum((a - mx) ** 2 for a in x)
    if sxx == 0:
        raise no_value()
    sxy = mp.fsum((a - mx) * (b - my) for a, b in zip(x, y, strict=True))
    slope = sxy / sxx
    return {"slope": slope, "intercept": my - slope * mx}


def line_fit_s(x: Sequence[mpf], y: Sequence[mpf]) -> dict:
    """Route S: the normal equations solved by mpmath.lu_solve."""
    n = len(x)
    a = mp.matrix([[n, mp.fsum(x)], [mp.fsum(x), mp.fsum(v * v for v in x)]])
    b = mp.matrix([mp.fsum(y), mp.fsum(u * v for u, v in zip(x, y, strict=True))])
    sol = mp.lu_solve(a, b)
    return {"slope": sol[1], "intercept": sol[0]}


def o_langley_fit(*a: mpf) -> dict:
    """Route O of langley_fit: the first half of a is the airmass, the second the magnitude."""
    h = len(a) // 2
    return line_fit_o(a[:h], a[h:])


def s_langley_fit(*a: mpf) -> dict:
    """Route S of langley_fit."""
    h = len(a) // 2
    return line_fit_s(a[:h], a[h:])


# Section: magnitudes.


def p10(x: mpf) -> mpf:
    """10^x, NoValueError when it is not representable (far above any float)."""
    if x > 400:
        raise no_value()
    return mpf(10) ** x


def o_magnitude_from_flux_ratio(r: mpf) -> mpf:
    """Route O: -2.5 log10 r."""
    return -mpf(5) / 2 * mp.log10(r)


def s_magnitude_from_flux_ratio(r: mpf) -> mpf:
    """Route S: -2.5 ln r / ln 10."""
    return -mpf(5) / 2 * mp.log(r) / mp.log(10)


def o_flux_ratio_from_magnitude(dm: mpf) -> mpf:
    """Route O: 10^(-0.4 dm)."""
    return p10(-dm * 2 / 5)


def s_flux_ratio_from_magnitude(dm: mpf) -> mpf:
    """Route S: exp(-0.4 ln(10) dm)."""
    if dm < -1000:
        raise no_value()
    return mp.exp(-dm * 2 * mp.log(10) / 5)


def o_magnitude_sum(m1: mpf, m2: mpf) -> mpf:
    """Route O: -2.5 log10(10^(-0.4 m1) + 10^(-0.4 m2))."""
    return -mpf(5) / 2 * mp.log10(mpf(10) ** (-m1 * 2 / 5) + mpf(10) ** (-m2 * 2 / 5))


def s_magnitude_sum(m1: mpf, m2: mpf) -> mpf:
    """Route S: min(m1, m2) - 2.5 log10(1 + 10^(-0.4 |m1 - m2|))."""
    lo = min(m1, m2)
    return lo - mpf(5) / 2 * mp.log10(1 + mpf(10) ** (-abs(m1 - m2) * 2 / 5))


def o_distance_modulus(d: mpf) -> mpf:
    """Route O: 5 log10(d) - 5, d in parsec."""
    return 5 * mp.log10(d) - 5


def s_distance_modulus(d: mpf) -> mpf:
    """Route S: 5 ln(d / 10) / ln 10."""
    return 5 * mp.log(d / 10) / mp.log(10)


def o_distance_from_modulus(mu: mpf) -> mpf:
    """Route O: 10^(0.2 mu + 1) parsec."""
    return p10(mu / 5 + 1)


def s_distance_from_modulus(mu: mpf) -> mpf:
    """Route S: 10 exp(0.2 ln(10) mu)."""
    if mu > 2000:
        raise no_value()
    return 10 * mp.exp(mu * mp.log(10) / 5)


def o_absolute_magnitude(m: mpf, d: mpf) -> mpf:
    """Route O: m - 5 log10(d) + 5."""
    return m - 5 * mp.log10(d) + 5


def s_absolute_magnitude(m: mpf, d: mpf) -> mpf:
    """Route S: m - 5 log10(d / 10)."""
    return m - 5 * mp.log(d / 10) / mp.log(10)


def o_magnitude_per_pixel(mu: mpf, area: mpf) -> mpf:
    """Route O: mu - 2.5 log10(area)."""
    return mu - mpf(5) / 2 * mp.log10(area)


def s_magnitude_per_pixel(mu: mpf, area: mpf) -> mpf:
    """Route S: -2.5 log10 of the flux per unit area times the area."""
    return -mpf(5) / 2 * mp.log10(mpf(10) ** (-mu * 2 / 5) * area)


def o_count_rate(m: mpf, zp: mpf) -> mpf:
    """Route O: 10^(-0.4 (m - zp))."""
    return p10(-(m - zp) * 2 / 5)


def s_count_rate(m: mpf, zp: mpf) -> mpf:
    """Route S: 10^(-0.4 m) / 10^(-0.4 zp)."""
    if zp - m > 1000:
        raise no_value()
    return mp.exp(-m * 2 * mp.log(10) / 5) / mp.exp(-zp * 2 * mp.log(10) / 5)


# Section: flux densities.


def o_ab_magnitude(f: mpf) -> mpf:
    """Route O: 8.90 - 2.5 log10(f / Jy)."""
    return mpf(AB_JY) - mpf(5) / 2 * mp.log10(f)


def s_ab_magnitude(f: mpf) -> mpf:
    """Route S: the definition in cgs units, -2.5 log10(f 1e-23) - 48.60."""
    return -mpf(5) / 2 * mp.log10(f * mpf(10) ** -23) - mpf("48.60")


def o_flux_density_from_ab(m: mpf) -> mpf:
    """Route O: 10^(0.4 (8.90 - m)) Jy."""
    return p10((mpf(AB_JY) - m) * 2 / 5)


def s_flux_density_from_ab(m: mpf) -> mpf:
    """Route S: the cgs definition solved for the flux density, in Jy."""
    if m < -1000:
        raise no_value()
    return mp.exp(-(m + mpf("48.60")) * 2 * mp.log(10) / 5) * mpf(10) ** 23


def o_st_magnitude(f: mpf) -> mpf:
    """Route O: -2.5 log10(f) - 21.10."""
    return -mpf(5) / 2 * mp.log10(f) - mpf(ST)


def s_st_magnitude(f: mpf) -> mpf:
    """Route S: the same with ln."""
    return -mpf(5) / 2 * mp.log(f) / mp.log(10) - mpf(ST)


def o_flux_density_from_st(m: mpf) -> mpf:
    """Route O: 10^(-0.4 (m + 21.10))."""
    return p10(-(m + mpf(ST)) * 2 / 5)


def s_flux_density_from_st(m: mpf) -> mpf:
    """Route S: exp(-0.4 ln(10) (m + 21.10))."""
    if m < -1000:
        raise no_value()
    return mp.exp(-(m + mpf(ST)) * 2 * mp.log(10) / 5)


def o_flux_nu_from_lambda(f: mpf, lam: mpf) -> mpf:
    """Route O: f_nu [Jy] = 1e23 f_lambda lambda^2 / c, lambda in angstrom."""
    return mpf(10) ** 23 * f * lam * lam / C_ANGSTROM


def s_flux_nu_from_lambda(f: mpf, lam: mpf) -> mpf:
    """Route S: f_nu = f_lambda |d lambda / d nu| with nu = c / lambda (mpmath.diff)."""
    nu = C_ANGSTROM / lam
    dlam = mp.diff(lambda v: C_ANGSTROM / v, nu)
    return mpf(10) ** 23 * f * abs(dlam)


def o_flux_lambda_from_nu(f: mpf, lam: mpf) -> mpf:
    """Route O: f_lambda = 1e-23 f_nu c / lambda^2."""
    return f * C_ANGSTROM / (lam * lam) / mpf(10) ** 23


def s_flux_lambda_from_nu(f: mpf, lam: mpf) -> mpf:
    """Route S: f_nu |d nu / d lambda| (mpmath.diff)."""
    dnu = mp.diff(lambda v: C_ANGSTROM / v, lam)
    return f * abs(dnu) / mpf(10) ** 23


# Section: plate scale and diffraction.


def o_plate_scale(f: mpf) -> mpf:
    """Route O: 1 / f radian per unit length."""
    return 1 / f


def s_plate_scale(f: mpf) -> mpf:
    """Route S: the derivative of atan(x / f) at x = 0 (mpmath.diff)."""
    return mp.diff(lambda x: mp.atan(x / f), 0)


def o_angular_size(s: mpf, f: mpf) -> mpf:
    """Route O: 2 atan(s / (2 f))."""
    return 2 * mp.atan(s / (2 * f))


def s_angular_size(s: mpf, f: mpf) -> mpf:
    """Route S: the angle between the rays to the two ends, from their dot and cross products."""
    h = s / 2
    return mp.atan2(2 * h * f, f * f - h * h)


def o_size_from_angle(a: mpf, f: mpf) -> mpf:
    """Route O: 2 f tan(a / 2)."""
    return 2 * f * mp.tan(a / 2)


def s_size_from_angle(a: mpf, f: mpf) -> mpf:
    """Route S: 2 f sin(a) / (1 + cos(a))."""
    return 2 * f * mp.sin(a) / (1 + mp.cos(a))


def o_focal_plane_angle(x: mpf, f: mpf) -> mpf:
    """Route O: atan(x / f)."""
    return mp.atan(x / f)


def s_focal_plane_angle(x: mpf, f: mpf) -> mpf:
    """Route S: asin(x / sqrt(x^2 + f^2))."""
    return mp.asin(x / mp.sqrt(x * x + f * f))


def o_focal_plane_offset(a: mpf, f: mpf) -> mpf:
    """Route O: f tan(a)."""
    return f * mp.tan(a)


def s_focal_plane_offset(a: mpf, f: mpf) -> mpf:
    """Route S: f sin(a) / cos(a)."""
    return f * mp.sin(a) / mp.cos(a)


def airy() -> mpf:
    """Return the first zero of J1 divided by pi."""
    return mp.besseljzero(1, 1) / mp.pi


def o_diffraction_limit(lam: mpf, d: mpf) -> mpf:
    """Route O: asin(j_{1,1} / pi lambda / D)."""
    u = airy() * lam / d
    if u > 1:
        raise no_value()
    return mp.asin(u)


def s_diffraction_limit(lam: mpf, d: mpf) -> mpf:
    """Route S: the first zero of the Airy amplitude J1(pi D sin t / lambda), by mpmath.findroot."""
    j = mp.findroot(lambda v: mp.besselj(1, v), mpf("3.8"))
    u = j / mp.pi * lam / d
    if u > 1:
        raise no_value()
    return mp.asin(u)


# Section: signal to noise.


def noise_sum(sky: mpf, dark: mpf, rn: mpf, n: mpf, t: mpf) -> mpf:
    """Return the noise variance without the source: n ((sky + dark) t + rn^2)."""
    return n * ((sky + dark) * t + rn * rn)


def o_signal_to_noise(*args: mpf) -> mpf:
    """Route O: S t / sqrt(S t + n (B t + D t + R^2)); args are src, sky, dark, rn, n, t."""
    src, sky, dark, rn, n, t = args
    v = src * t + noise_sum(sky, dark, rn, n, t)
    if v == 0:
        raise no_value()
    return src * t / mp.sqrt(v)


def s_signal_to_noise(*args: mpf) -> mpf:
    """Route S: the ratio from the rates per unit time, S sqrt(t) / sqrt(S + n(B + D + R^2/t)).

    The args are src, sky, dark, rn, n, t.
    """
    src, sky, dark, rn, n, t = args
    v = src + n * (sky + dark + rn * rn / t)
    if v == 0:
        raise no_value()
    return src * mp.sqrt(t) / mp.sqrt(v)


def o_exposure_time(*args: mpf) -> mpf:
    """Route O: the positive root t of S^2 t^2 - q^2 (S + n (B + D)) t - q^2 n R^2 = 0.

    The args are q, src, sky, dark, rn, n.
    """
    q, src, sky, dark, rn, n = args
    a = q * q * (src + n * (sky + dark))
    return (a + mp.sqrt(a * a + 4 * src * src * q * q * n * rn * rn)) / (2 * src * src)


def s_exposure_time(*args: mpf) -> mpf:
    """Route S: the root of signal_to_noise(t) = q by bisection on a doubling bracket.

    The args are q, src, sky, dark, rn, n.
    """
    q, src, sky, dark, rn, n = args
    hi = mpf(1)
    while o_signal_to_noise(src, sky, dark, rn, n, hi) < q:
        hi *= 2
    lo = hi / 2
    while lo > mpf(10) ** -300 and o_signal_to_noise(src, sky, dark, rn, n, lo) > q:
        lo /= 2
    return bisect(lambda t: o_signal_to_noise(src, sky, dark, rn, n, t) - q, lo, hi)


def o_limiting_source_rate(*args: mpf) -> mpf:
    """Route O: S = (q^2 + sqrt(q^4 + 4 q^2 N)) / (2 t), N the noise variance without the source.

    The args are q, t, sky, dark, rn, n.
    """
    q, t, sky, dark, rn, n = args
    v = noise_sum(sky, dark, rn, n, t)
    return (q * q + mp.sqrt(q**4 + 4 * q * q * v)) / (2 * t)


def s_limiting_source_rate(*args: mpf) -> mpf:
    """Route S: the root of signal_to_noise(S) = q by bisection on a doubling bracket.

    The args are q, t, sky, dark, rn, n.
    """
    q, t, sky, dark, rn, n = args
    hi = mpf(1)
    while o_signal_to_noise(hi, sky, dark, rn, n, t) < q:
        hi *= 2
    lo = mpf(0)
    return bisect(lambda s: o_signal_to_noise(s, sky, dark, rn, n, t) - q, lo, hi)


# Section: the observer's sky.


def unit(h: mpf, dec: mpf) -> list:
    """Return the unit vector of hour angle h (west positive) and declination dec.

    Frame: z to the celestial pole, x to the meridian (h = 0), y to the east.
    """
    return [mp.cos(dec) * mp.cos(h), -mp.cos(dec) * mp.sin(h), mp.sin(dec)]


def zenith(lat: mpf) -> list:
    """Return the unit vector of the zenith of latitude lat."""
    return [mp.cos(lat), mpf(0), mp.sin(lat)]


def dot(a: Sequence, b: Sequence) -> mpf:
    """Dot product."""
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a: Sequence, b: Sequence) -> list:
    """Cross product."""
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def o_zenith_distance(h: mpf, dec: mpf, lat: mpf) -> mpf:
    """Route O: the haversine form 2 asin(sqrt(hav(lat - dec) + cos lat cos dec hav h))."""
    hav = mp.sin((lat - dec) / 2) ** 2 + mp.cos(lat) * mp.cos(dec) * mp.sin(h / 2) ** 2
    return 2 * mp.asin(mp.sqrt(min(hav, mpf(1))))


def s_zenith_distance(h: mpf, dec: mpf, lat: mpf) -> mpf:
    """Route S: atan2(|s x z|, s . z) of the unit vectors."""
    s, z = unit(h, dec), zenith(lat)
    c = cross(s, z)
    return mp.atan2(mp.sqrt(dot(c, c)), dot(s, z))


def o_parallactic_angle(h: mpf, dec: mpf, lat: mpf) -> mpf:
    """Route O: atan2(sin h cos lat, sin lat cos dec - cos lat sin dec cos h)."""
    y = mp.sin(h) * mp.cos(lat)
    x = mp.sin(lat) * mp.cos(dec) - mp.cos(lat) * mp.sin(dec) * mp.cos(h)
    if x == 0 and y == 0:
        raise no_value()
    return mp.atan2(y, x)


def s_parallactic_angle(h: mpf, dec: mpf, lat: mpf) -> mpf:
    """Route S: the signed angle at the object from the pole direction to the zenith direction."""
    s = unit(h, dec)
    pole = [mpf(0), mpf(0), mpf(1)]
    z = zenith(lat)
    tp = [p - dot(pole, s) * c for p, c in zip(pole, s, strict=True)]
    tz = [p - dot(z, s) * c for p, c in zip(z, s, strict=True)]
    # Angle from tp to tz, positive in the sense of the rotation about -s (west of north).
    return mp.atan2(-dot(s, cross(tp, tz)), dot(tp, tz))


def o_hour_angle_at_zenith_distance(z: mpf, dec: mpf, lat: mpf) -> mpf:
    """Route O: acos((cos z - sin lat sin dec) / (cos lat cos dec)), in [0, pi]."""
    den = mp.cos(lat) * mp.cos(dec)
    if den == 0:
        raise no_value()
    c = (mp.cos(z) - mp.sin(lat) * mp.sin(dec)) / den
    if c > 1 or c < -1:
        raise no_value()
    return mp.acos(c)


def s_hour_angle_at_zenith_distance(z: mpf, dec: mpf, lat: mpf) -> mpf:
    """Route S: the root of zenith_distance(h) = z on [0, pi] (the distance rises with |h|)."""
    lo, hi = s_zenith_distance(mpf(0), dec, lat), s_zenith_distance(mp.pi, dec, lat)
    if z < lo or z > hi:
        raise no_value()
    return bisect(lambda h: s_zenith_distance(h, dec, lat) - z, mpf(0), mp.pi)


# Section: helpers.


def bisect(f: Callable[[mpf], mpf], lo: mpf, hi: mpf) -> mpf:
    """Return the root of f on [lo, hi] (a sign change) to the working precision."""
    flo = f(lo)
    if flo == 0:
        return lo
    for _ in range(4 * mp.mp.prec):
        mid = (lo + hi) / 2
        if mid in (lo, hi):
            break
        fm = f(mid)
        if fm == 0:
            return mid
        if (fm < 0) == (flo < 0):
            lo, flo = mid, fm
        else:
            hi = mid
    return (lo + hi) / 2


# Section: route X (numpy and scipy in float64, textbook forms).


def x_exponential(z: float, r: float) -> float:
    """scipy.integrate.quad of the textbook integrand exp(-(sqrt(r^2 + s^2 + 2 r s c) - r))."""
    c = math.cos(z)

    def f(s: float) -> float:
        return math.exp(-(math.sqrt(r * r + s * s + 2 * r * s * c) - r))

    val, _ = integrate.quad(f, 0, np.inf, limit=200)
    return float(val)


def x_noise(a: Sequence[float]) -> float:
    """Return n (B t + D t + R^2) for the argument order of signal_to_noise."""
    _, b, d, rn, n, t = a
    return n * (b * t + d * t + rn * rn)


X_FORMS: dict[str, Callable[..., object]] = {
    "airmass_plane_parallel": lambda z: 1 / np.cos(z),
    "airmass_spherical": lambda z, r: np.sqrt((r * np.cos(z)) ** 2 + 2 * r + 1) - r * np.cos(z),
    "airmass_exponential": x_exponential,
    "refraction_from_apparent": lambda z, n: np.arcsin(n * np.sin(z)) - z,
    "refraction_from_true": lambda z, n: z - np.arcsin(np.sin(z) / n),
    "differential_refraction": lambda z, n1, n2: np.arcsin(np.sin(z) / n1)
    - np.arcsin(np.sin(z) / n2),
    "refraction_tan_series": lambda z, a, b: a * np.tan(z) + b * np.tan(z) ** 3,
    "observed_magnitude": lambda m, k, x: m + k * x,
    "extra_atmospheric_magnitude": lambda m, k, x: m - k * x,
    "transmission": lambda tau, x: np.exp(-tau * x),
    "extinction_from_optical_depth": lambda tau: 2.5 * np.log10(np.e) * tau,
    "optical_depth_from_extinction": lambda k: 0.4 * np.log(10) * k,
    "magnitude_from_flux_ratio": lambda r: -2.5 * np.log10(r),
    "flux_ratio_from_magnitude": lambda dm: 10 ** (-0.4 * dm),
    "magnitude_sum": lambda m1, m2: -2.5 * np.log10(10 ** (-0.4 * m1) + 10 ** (-0.4 * m2)),
    "distance_modulus": lambda d: 5 * np.log10(d) - 5,
    "distance_from_modulus": lambda mu: 10 ** (0.2 * mu + 1),
    "absolute_magnitude": lambda m, d: m - 5 * np.log10(d) + 5,
    "magnitude_per_pixel": lambda mu, a: mu - 2.5 * np.log10(a),
    "count_rate": lambda m, zp: 10 ** (-0.4 * (m - zp)),
    "ab_magnitude": lambda f: -2.5 * np.log10(f * 1e-23) - 48.60,
    "flux_density_from_ab": lambda m: 10 ** (-0.4 * (m + 48.60)) * 1e23,
    "st_magnitude": lambda f: -2.5 * np.log10(f) - 21.10,
    "flux_density_from_st": lambda m: 10 ** (-0.4 * (m + 21.10)),
    "flux_nu_from_lambda": lambda f, lam: 3.33564095e-19 * lam * lam * f * 1e23,
    "flux_lambda_from_nu": lambda f, lam: 2.99792458e18 * f * 1e-23 / (lam * lam),
    "plate_scale": lambda f: 1 / f,
    "angular_size": lambda s, f: 2 * np.arctan(s / (2 * f)),
    "size_from_angle": lambda a, f: 2 * f * np.tan(a / 2),
    "focal_plane_angle": lambda x, f: np.arctan(x / f),
    "focal_plane_offset": lambda a, f: f * np.tan(a),
    "diffraction_limit": lambda lam, d: np.arcsin(1.21966989 * lam / d),
    "signal_to_noise": lambda *a: a[0] * a[5] / np.sqrt(a[0] * a[5] + x_noise(a)),
    "exposure_time": lambda q, s, b, d, rn, n: (
        q * q * (s + n * (b + d))
        + np.sqrt((q * q * (s + n * (b + d))) ** 2 + 4 * s * s * q * q * n * rn * rn)
    )
    / (2 * s * s),
    "limiting_source_rate": lambda q, t, b, d, rn, n: (
        q * q + np.sqrt(q**4 + 4 * q * q * n * (b * t + d * t + rn * rn))
    )
    / (2 * t),
    "zenith_distance": lambda h, dec, lat: np.arccos(
        np.sin(lat) * np.sin(dec) + np.cos(lat) * np.cos(dec) * np.cos(h)
    ),
    "parallactic_angle": lambda h, dec, lat: np.arctan2(
        np.sin(h), np.tan(lat) * np.cos(dec) - np.sin(dec) * np.cos(h)
    ),
    "hour_angle_at_zenith_distance": lambda z, dec, lat: np.arccos(
        (np.cos(z) - np.sin(lat) * np.sin(dec)) / (np.cos(lat) * np.cos(dec))
    ),
}


def x_value(name: str, args: Sequence[float]) -> object:
    """Route X value of a function (a dict for a struct result), or None."""
    a = [float(v) for v in args]
    with np.errstate(all="ignore"):
        if name == "langley_fit":
            h = len(a) // 2
            slope, intercept = np.polyfit(np.array(a[:h]), np.array(a[h:]), 1)
            return {"slope": float(slope), "intercept": float(intercept)}
        form = X_FORMS.get(name)
        if form is None:
            return None
        v = float(form(*a))
    return v if math.isfinite(v) else None


# Section: seeing and the Dawes limit (src/seeing.rs).


def o_dawes_limit(d: mpf) -> mpf:
    """Route O: 116 / D arcsec with D in mm, in radians (pi / 648000 rad per arcsec)."""
    return 116 / d * mp.pi / 648000


def s_dawes_limit(d: mpf) -> mpf:
    """Route S: 116 / (3600 D) degrees, converted with mp.radians."""
    return mp.radians(mp.mpf(116) / (3600 * d))


def o_seeing_fwhm_fried(lam: mpf, r0: mpf) -> mpf:
    """Route O: 0.98 lambda / r0 (long-exposure FWHM, Fried 1966)."""
    return mp.mpf("0.98") * lam / r0


def s_seeing_fwhm_fried(lam: mpf, r0: mpf) -> mpf:
    """Route S: 98 lambda / (100 r0), in integer arithmetic on the factor."""
    return mp.mpf(98) * lam / (100 * r0)


def o_seeing_fwhm_power(fwhm_ref: mpf, lam: mpf, lam_ref: mpf) -> mpf:
    """Route O: fwhm_ref exp(-ln(lam / lam_ref) / 5)."""
    return fwhm_ref * mp.exp(-mp.log(lam / lam_ref) / 5)


def s_seeing_fwhm_power(fwhm_ref: mpf, lam: mpf, lam_ref: mpf) -> mpf:
    """Route S: fwhm_ref (lam / lam_ref)^(-1/5) with mp.power."""
    return fwhm_ref * mp.power(lam / lam_ref, -mp.mpf(1) / 5)


def x_dawes_limit(d: float) -> float:
    """Route X: 116 / D arcsec in radians, numpy float64."""
    return 116.0 / d * np.pi / 648000.0


def x_seeing_fwhm_fried(lam: float, r0: float) -> float:
    """Route X: 0.98 lambda / r0, numpy float64."""
    return 0.98 * lam / r0


def x_seeing_fwhm_power(fwhm_ref: float, lam: float, lam_ref: float) -> float:
    """Route X: fwhm_ref (lam / lam_ref)^(-1/5), numpy float64."""
    return fwhm_ref * np.power(lam / lam_ref, -0.2)


X_FORMS.update(
    {
        "dawes_limit": x_dawes_limit,
        "seeing_fwhm_fried": x_seeing_fwhm_fried,
        "seeing_fwhm_power": x_seeing_fwhm_power,
    }
)
