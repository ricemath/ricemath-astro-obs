"""Write r/README.md: the user page.

The function sections are copied from docs/pages/functions.md.
"""
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ref = (ROOT / "docs/pages/functions.md").read_text()

def readme_link(match: re.Match[str]) -> str:
    """Resolve a shared page's relative link from the R README folder."""
    target, anchor, fragment = match[1].partition("#")
    relative = os.path.relpath(ROOT / "docs/pages" / target, ROOT / "r")
    return f"]({relative}{anchor}{fragment})"


ref = re.sub(r"\]\(((?![A-Za-z][A-Za-z0-9+.-]*:|#|/)[^)\s]+)\)", readme_link, ref)
langs = re.findall(r"^\*\*Languages:\*\*.*$", ref, re.MULTILINE)[0]
footer = ref[ref.index("---\n**[justanyone.com]"):]
start = ref.index("## Airmass")
end = ref.index("\n---\n**[justanyone.com]")
functions = ref[start:end].rstrip() + "\n"
words_start = ref.index("## Words to know")
words_text = ref[words_start:start].replace("## Words to know", "**Words to know**", 1)
words_text = words_text.rstrip() + "\n"
intro = re.findall(r"## In plain words\n\n(.*?)\n\n", ref, re.DOTALL)[0]

PROSE_1 = (
    "`ricemathastroobs` is the R package of this library. It gives you each "
    "function as a plain R function. You need no knowledge of Rust or C."
)
PROSE_2 = (
    "A function that gets an input it refuses stops with an R error of class `ricemath_error`. "
    "Your program goes on if you catch it. The message names the "
    "input and the reason. The error also holds `status`, `field` and `reason`."
)
PROSE_3 = (
    "`InvalidInput` means an input is outside its allowed range. `NoValue` "
    "means the inputs are valid, but no finite result exists."
)
PROSE_4 = (
    "All angles are in radians. Each function takes numbers and gives back "
    "a number. Add `single = TRUE` to calculate in single precision."
)

SETTINGS_1 = (
    "The settings are an object from `settings_new()`. Use `settings_from_file(path)`, "
    "`settings_from_env()`, `settings_from_process()`, `settings_get(s, key)`, `settings_set(s,"
    " key, value)`, `settings_set_named(s, key, name)`, `settings_apply_yaml(s, text)`, "
    "`settings_apply_env_text(s, text)`, `settings_apply_env_var(s, name, value)`, "
    "`settings_yaml(s)` (the written text), `settings_fingerprint(s)`, `settings_validate(s)`, "
    "`settings_describe(s)` and `settings_copy(s)`."
)
SETTINGS_2 = (
    "Each function that has a settings form in the library takes the argument `settings = "
    "NULL`. With it, name the other arguments; the selector arguments (curve, air set, "
    "convention) are not read, because the settings hold them. For example `dawes_limit(100, "
    "settings = s)`."
)
SETTINGS_3 = (
    "The layers, from the first to the last: the defaults, the file that the variable "
    "`RICEMATH_CONFIG` names, the variables `RICEMATH_ASTROOBS_*`, the calls of your program, "
    "and the settings argument of a call. The package does not look for a file in any folder. "
    "The C library reads the config text (`.yml` or `.env`); the package only reads the file "
    "and the variables. A call without the settings argument gives the same bits as before. A "
    "refused text stops with the error type of the package; the error holds the key and the "
    "line. The error has the fields `key` and `line`."
)

page = f"""# ricemathastroobs

{langs}

{intro}

{PROSE_1}

## Install

You need R 4.0 or later, a C compiler, and Rust (cargo). The package uses the C library of \
this project, so first build that library, then install the package. Run these commands in a \
shell, one after the other, from an empty folder:

```sh
git clone https://github.com/ricemath/ricemath-astro-obs.git
cd ricemath-astro-obs
cargo build --release -p ricemath-astro-obs-capi
RICEMATH_ASTRO_OBS_LIBDIR="$PWD/target/release" R CMD INSTALL r
```

The package is now installed. The library file is linked into the package, so you can delete \
or move the source folder after the install.

Then load it in your program:

```r
library(ricemathastroobs)
```

## Quick start

This program gets a result. It calculates the airmass and then the observed magnitude:

```r
library(ricemathastroobs)

zenith <- 1.2         # zenith distance in radians
radius_ratio <- 758   # planet radius / atmosphere height
airmass <- airmass_spherical(zenith, radius_ratio)
observed <- observed_magnitude(12.0, 0.2, airmass)  # 0.2 magnitudes per airmass
cat(sprintf("airmass: %.6f\\n", airmass))
cat(sprintf("observed magnitude: %.6f\\n", observed))
```

Output:

```text
airmass: 2.747780
observed magnitude: 12.549556
```

The numbers show how to call the functions. They are not data for a real night.

## How to read an error

{PROSE_2}

```r
library(ricemathastroobs)

result <- tryCatch(
  airmass_plane_parallel(2.0),  # 2.0 radians is below the horizon
  ricemath_error = function(e) e
)
cat("message:", conditionMessage(result), "\\n")
```

Output:

```text
message: zenith: must be finite, at least 0 and less than pi/2
```

{PROSE_3}

## Functions

{PROSE_4}

{words_text}
{functions}
## Settings

{SETTINGS_1}

{SETTINGS_2}

{SETTINGS_3}

## Settings metadata and uncertainty records

`astroobs_version()` returns the linked C library version. `settings_align()` returns the
settings block alignment in bytes, and `settings_key_count()` returns the number of keys.
`settings_info(index)` takes a zero-based index and returns `kind`, `default_value`, `min`,
`max`, `key`, `default_name`, `unit`, `citation`, `locator` and `text`, copied from the C record.
An out-of-range index raises `ricemath_error`.

`dust_extinction_magnitude_with_u(settings, wavelength_um, value, std_dev)` and
`stellar_colour_excess_with_u(settings, value, std_dev)` take one colour excess and its
standard deviation. They return a list with `value`, `std_dev` and the integer `note`.
`dust_extinction_magnitude_with_propagate(settings, wavelength_um, value, std_dev, corr = NULL)`
and `stellar_colour_excess_with_propagate(settings, value, std_dev, corr = NULL)` also return
`grad`, the derivative with respect to the colour excess. Each numeric argument is a
length-one double; `corr` is `NULL` or a length-one double for the 1 by 1 correlation matrix.
The wavelength is exact. A bad input raises `ricemath_error`; inspect `note` even on success
(0 means no note; the C header describes other codes).

These records include the independent uncertainty of `R_V` or the stellar-to-nebular factor
from the settings. They use explicit records because the package cannot create a new
independent atom in a caller-owned uncertain S3 class. The plain scalar settings forms
keep their names, for example `dust_extinction_magnitude(wavelength_um = 0.55,
colour_excess = 0.1, settings = s)` and `stellar_colour_excess(nebular_colour_excess = 1,
settings = s)`; the same `settings = s` convention applies to all 18 scalar settings forms
listed in the function sections above.

## Release notes

The newest release is first. The list shows what a user of R can see.

- **0.1.1**: first release of the R package.
  - It has all the functions of the library.
  - A refused input gives an R error that you can catch.

## Source

The source folder is [r](https://github.com/ricemath/ricemath-astro-obs/tree/main/r).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-astro-obs/issues).

{footer.rstrip()}
"""
path = ROOT / "r/README.md"
if "--settings-only" in sys.argv[1:]:
    # Refresh the R-specific section without also refreshing the shared function reference.
    marker = "## Settings metadata and uncertainty records\n"
    section = page[page.index(marker):page.index("## Release notes\n")]
    current = path.read_text()
    start = current.index(marker) if marker in current else current.index("## Release notes\n")
    end = current.index("## Release notes\n", start)
    page = current[:start] + section + current[end:]
path.write_text(page)
