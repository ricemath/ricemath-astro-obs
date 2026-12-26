# Numbers with an uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-astro-obs/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-astro-obs/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-astro-obs/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-astro-obs/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-astro-obs/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-astro-obs/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-astro-obs/blob/main/cobol/README.md)

Use this page when you know how well you measured an input and want to know how well you know the result. The plain calls of the other pages are enough for every other use.

The `Measured` type (with `Uncertain`, `Warning`, `WarningKind`, `Unavailable`, `Field` and `Fraction`) is shared by the ricemath libraries: it is the type of the crate `ricemath-core` (alias `num_core`), re-exported at `uncertain::`, so a `Measured` value of one ricemath library goes into a `_u` function of another with no conversion.

## When to use it

Use an uncertain call when each input has a standard deviation, such as the error of a zenith distance from a pointing model. The call gives the result and its standard deviation. `std_dev` is one standard deviation of an input or a result. It has the unit of the number it belongs to. For a temperature it is a difference. A `std_dev` of 0 means the input is exact.

## Without uncertainty nothing changes

The plain call keeps its name, its arguments, its type and its speed. It takes no new argument and needs nothing more to install. You can ignore this page and use the whole library.

## One example in each language

The plain call is on the left. The uncertain call is on the right. The change is one measured number, a value with its `std_dev`, for each input in the order of the plain function. The value of the uncertain result is the same as the plain result.

| Plain | Uncertain |
|---|---|
| `airmass_spherical(1.2, 758.0)` | `airmass_spherical_u(Measured::new(1.2, 0.01)?, Measured::exact(758.0))` |
| Gives `2.7478` | Gives `2.7478 +/- 0.0700` |

Rust, plain:

```rust
use ricemath_astro_obs::airmass::airmass_spherical;
let airmass = airmass_spherical(1.2_f64, 758.0)?;
println!("airmass = {airmass:.4}");
Ok::<(), ricemath_astro_obs::Error>(())
```

Rust, uncertain:

```rust
use ricemath_astro_obs::airmass::airmass_spherical_u;
use ricemath_astro_obs::uncertain::Measured;
let zenith = Measured::new(1.2_f64, 0.01)?;
let radius_ratio = Measured::exact(758.0_f64);
let airmass = airmass_spherical_u(zenith, radius_ratio)?;
println!("airmass = {:.4} +/- {:.4}", airmass.value, airmass.std_dev);
Ok::<(), ricemath_astro_obs::uncertain::UncertainError>(())
```

It prints:

```text
airmass = 2.7478 +/- 0.0700
```

The other languages use the same name for the call, with the same order of arguments. See the section on uncertain numbers in the page of each language: [Python](https://github.com/ricemath/ricemath-astro-obs/blob/main/python/README.md), [R](https://github.com/ricemath/ricemath-astro-obs/blob/main/r/README.md), [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md), [C# and .NET](https://github.com/ricemath/ricemath-astro-obs/blob/main/csharp/README.md) (the same name, with `Measured` arguments), [Go](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/go.md) (suffix `U`), [Ada](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md), [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md), [Excel](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) (suffix `_U`). In JavaScript, Perl and MATLAB the inputs count as independent.

## A warning

An input is near its limit when its value plus or minus 2 standard deviations leaves its range. You get the full result and a `near_limit` warning that names the input. It is not a failure. A value outside the range is an error, as in the plain call. Near a corner (a place where the formula changes with a very small step) the larger `std_dev` is given.

```rust
use ricemath_astro_obs::airmass::airmass_spherical_u;
use ricemath_astro_obs::uncertain::Measured;
let zenith = Measured::new(1.565_f64, 0.01)?;
let radius_ratio = Measured::exact(758.0_f64);
let airmass = airmass_spherical_u(zenith, radius_ratio)?;
let warning = airmass.warning.map(|w| w.to_string()).unwrap_or_default();
println!("airmass = {:.4} +/- {:.4} (warning: {warning})", airmass.value, airmass.std_dev);
Ok::<(), ricemath_astro_obs::uncertain::UncertainError>(())
```

It prints:

```text
airmass = 34.8021 +/- 6.7302 (warning: near_limit: zenith)
```

## An output that is unavailable

Some functions have a place where the formula jumps, and a `std_dev` there would be wrong. That output is unavailable, and the reason is given. The other outputs are normal. A function with one output gives an error. Move the nominal value away from the jump, or reduce the `std_dev`, and call again.

## Inputs that are linked

When errors of two inputs move together, give the correlation matrix to the `_propagate` form of the function. Without a matrix the inputs count as independent. A matrix must be symmetric, have 1 on the diagonal and be positive semidefinite, or the call gives an error.

## The method is first order

The `std_dev` of the result is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j]. Here g is the partial derivative of the result for each input, u the standard deviation and r the correlation (the identity when none is given). This is exact for a straight line. For a strong curve over the size of the `std_dev` it is an estimate.

A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`:

```text
std_dev is negative, infinite or NaN
```

## When a plus-or-minus is misleading: ratios and factors

A ratio of two measured numbers, such as a flux ratio or a line ratio, can have a large error below the line. Then the true range is not symmetric, and one standard deviation does not describe it.

1. **Below about 5 %.** If the relative error of the number below the line is under about 5 %, the usual result with its `std_dev` is sufficient.
2. **Above about 5 %.** Use the ratio interval of the ricemath-uncertain library (`ratio_interval`). Its page is [ratio of two measured numbers](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/guide/ratio-of-two-measured-numbers.md).
3. **A factor is not a normal error.** An error that is a factor, such as a mass known to 0.3 dex, is not a plus-or-minus. Then use the logarithm of the quantity, or the Monte Carlo function of ricemath-uncertain. The ratio interval is not correct for it.

Worked example. A flux ratio of 4.0 with a standard deviation of 0.4 is a relative error of 10 %, so the second rule applies. This library gives the magnitude difference with its standard deviation:

```rust
use ricemath_astro_obs::magnitude::magnitude_from_flux_ratio_u;
use ricemath_astro_obs::uncertain::Measured;
let ratio = Measured::new(4.0_f64, 0.4)?;
let magnitude = magnitude_from_flux_ratio_u(ratio)?;
println!("magnitude = {:.4} +/- {:.4}", magnitude.value, magnitude.std_dev);
Ok::<(), ricemath_astro_obs::uncertain::UncertainError>(())
```

It prints:

```text
magnitude = -1.5051 +/- 0.1086
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
