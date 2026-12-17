"""Write r/README.md: the user page, with the function sections copied from docs/pages/functions.md."""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ref = (ROOT / "docs/pages/functions.md").read_text()
langs = re.search(r"^\*\*Languages:\*\*.*$", ref, re.M).group(0)
footer = ref[ref.index("---\n**[justanyone.com]"):]
words = ref[ref.index("**Words to know**") if "**Words to know**" in ref else ref.index("## Words to know"):]
start = ref.index("## Airmass")
end = ref.index("\n---\n**[justanyone.com]")
functions = ref[start:end].rstrip() + "\n"
words_start = ref.index("## Words to know")
words_text = ref[words_start:start].replace("## Words to know", "**Words to know**", 1).rstrip() + "\n"
intro = re.search(r"## In plain words\n\n(.*?)\n\n", ref, re.S).group(1)

page = f"""# ricemathastroobs

{langs}

{intro}

`ricemathastroobs` is the R package of this library. It gives you each function as a plain R function. You need no knowledge of Rust or C.

## Install

You need R 4.0 or later and a C compiler. Install the package from its source folder:

```sh
R CMD INSTALL r
```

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

A function that gets an input it refuses stops with an R error of class `ricemath_error`. Your program goes on if you catch it. The message names the input and the reason. The error also holds `status`, `field` and `reason`.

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

`InvalidInput` means an input is outside its allowed range. `NoValue` means the inputs are valid, but no finite result exists.

## Functions

All angles are in radians. Each function takes numbers and gives back a number. Add `single = TRUE` to calculate in single precision.

{words_text}
{functions}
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
(ROOT / "r/README.md").write_text(page)
