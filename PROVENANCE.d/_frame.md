# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S, including `mpmath.quad`, `mpmath.diff`, `mpmath.besseljzero`, `mpmath.findroot`, `mpmath.lu_solve`), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X values (float64 of the textbook forms, `numpy.polyfit`) |
| scipy (`scipy.integrate.quad`) | 1.18.1 | BSD-3-Clause | documentation | route X values of the exponential-atmosphere airmass; source not read |
| Rust `libm` crate | 0.2.16 (locked in `Cargo.lock`) | MIT (`Cargo.toml` and `LICENSE.txt` checked) | source and licence notices | source for the native Ada float helpers in a dependent task; keep each ported function's licence notice; implementation source not read for this prerequisite |
| astropy | as published | BSD-3-Clause | documentation and code after a check | named by the plan row ASTRO-5 as a source; not installed, not read, no code copied |
| Chapman, S. (1931), the absorption of radiation by an exponential atmosphere at grazing incidence | as published | paper (cite, no text copied) | text | the usual source of the Chapman integral; not read (`read: none`) |
| Oke, J. B. and Gunn, J. E. (1983), the AB magnitude system | as published | paper (cite, no text copied) | text | the usual source of the AB definition (zero point 48.60); not read |
| Howell, S. B., Handbook of CCD Astronomy | as published | book (cite, no text copied) | text | the usual source of the CCD equation; not read |
<!-- parts -->

Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04.

The oracle packages live in a separate Python environment (owner approval 2026-11-30). The seed session
CALLED mpmath, numpy and scipy for values only; it did not READ their source to write the Rust code. The
Rust code is written new from the mathematical relations (the chord of a spherical shell, the line
integral of an exponential atmosphere and Chapman's finite form of it, Snell's law, Bouguer's law, the
magnitude scale and the AB and ST definitions, `f_nu = f_lambda lambda^2 / c`, the CCD equation and its
quadratic inverses, the gnomonic focal plane, the first zero of `J1`, the spherical triangle of the
pole, the zenith and the object). No upstream code is ported. The stable forms of the stub docs (for
example the quotient form of the chord, the single `asin` of the refraction with `n - 1` exact, the
haversine forms, `ln_1p` in the magnitude sum, `hypot` in the inverses, the exp-sinh quadrature) were
derived in the seed session from these relations and checked against the oracle with a numpy mirror.

There is no independent astronomy package among the validation routes of the seed. A later row may add a
comparison with astropy or published tables when a session reads them; that row adds the source as read
in the table above first.

The constants: `AIRY_FIRST_ZERO` is the first zero of `J1` divided by pi, computed by mpmath; the speed of
light is exact by the SI definition of the metre; 8.90 and 21.10 come from the definitions of the AB and
ST systems (48.60 and 21.10) and the jansky (1e-23 erg s^-1 cm^-2 Hz^-1).

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes or of astropy while writing this repository. Nothing was downloaded.

## Citation table

The specs ([airmass](spec/airmass.yaml), [Chapman](spec/chapman.yaml), [refraction](spec/refraction.yaml), [extinction](spec/extinction.yaml), [magnitude](spec/magnitude.yaml), [flux density](spec/fluxdensity.yaml), [SNR](spec/snr.yaml), [plate scale](spec/platescale.yaml), [horizon](spec/horizon.yaml)) and [NOTICE](NOTICE) record these sources.

| Source | Use | Read | Locator |
|---|---|---|---|
| Chapman, S. (1931), absorption of radiation by an exponential atmosphere at grazing incidence | Chapman integral | none | missing |
| Oke, J. B. and Gunn, J. E. (1983), AB magnitude system | AB definition | none | missing |
| Howell, S. B., *Handbook of CCD Astronomy* | CCD equation | none | missing |
| Astropy (BSD-3-Clause), named by the plan | not installed or read; no code copied | none | missing |
| Standard relations of spherical astronomy, photometry and geometrical optics | the formulas | none | missing |
| mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 (BSD-3-Clause) | reference values only; source code not read; specs record `read: none` for the cited numpy/scipy route X values | none | missing |

Licence of the crate: `MIT OR Apache-2.0`, as declared in [Cargo.toml](Cargo.toml).
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
| https://arxiv.org/pdf/astro-ph/9911459 | 2026-12-24 | 351f385a659e702a718599ab62e83d13acb7c6a36ee717b2373cdb9e56488b71 | not kept: docs/sources/arxiv-astro-ph-9911459.pdf |
| https://arxiv.org/pdf/astro-ph/0305257 | 2026-12-24 | 14484659553caefc37c6e1b69909924ddb81e2289fcbea49bb8fbd16df256ee8 | not kept: docs/sources/arxiv-astro-ph-0305257.pdf |
| https://arxiv.org/pdf/1502.04080 | 2026-12-24 | af78455c96770f01287b74e1a831b7eedfcea2002d86d2ae135e86a48bf192b0 | not kept: docs/sources/arxiv-1502.04080.pdf |
| https://arxiv.org/pdf/astro-ph/0507293 | 2026-12-24 | 3bd5bc2f7d011ffeb64c236e8e6d6414b63b023ad13d23b18a613f4b81b091b1 | not kept: docs/sources/arxiv-astro-ph-0507293.pdf |
| https://en.wikipedia.org/wiki/Air_mass_(astronomy) | 2026-12-24 | CC BY-SA 4.0 | via the task text (the equations and the paper names of the section "Interpolative formulas") | the six interpolative air mass formulas of `src/airmass.rs` |
