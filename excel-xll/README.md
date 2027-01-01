# Native Excel XLL

This is the C-library binding for 64-bit Windows Excel. See
[installation and function reference](../docs/excel-xll.md) for the numerical worksheet functions.

The stateless metadata functions take no arguments except where shown:

| Worksheet function | Result |
| --- | --- |
| `ASTROOBS.VERSION()` | Version text from the linked C library. |
| `ASTROOBS.SETTINGS_ALIGN()` | Alignment in bytes required by a C settings block. |
| `ASTROOBS.SETTINGS_KEY_COUNT()` | Number of keys in the C settings schema. |
| `ASTROOBS.SETTINGS_INFO(index)` | One row: kind, default value, min, max, key, default name, unit, citation, locator, text. |

The schema index is zero based. Negative, fractional, nonfinite and out-of-range indices give
`#NUM!`. Leave ten cells free for the information row. The numeric metadata describe the C ABI;
these functions do not create settings objects.

Worksheet cells cannot own the aligned opaque settings pointer required by the C settings API.
The XLL therefore does not expose settings construction, mutation, config parsing, serialization,
or the functions that consume a settings block, including their uncertain and C number forms.
The number forms of this language come with their own task. These exclusions
are listed individually in [language coverage](../docs/language-coverage.md). Use the plain
worksheet functions with explicit numerical arguments instead. An opaque pointer encoded as a
cell number would lose ownership and could outlive its allocation during recalculation.

The single C harness replays `tests/data/spectrum.tsv`, `tests/data/uncertain_reference.tsv` and
numerical fixtures through the existing replay helpers. `tests/metadata.h` checks the four metadata
exports against the linked C API, all schema keys, and invalid indices. These metadata exports
have no numerical reference rows in `tests/data/`; their expected values come from the C ABI.
The harness also checks registration names, types, counts and documentation for every export.
Build and run it with the XLL steps documented in the function reference.
