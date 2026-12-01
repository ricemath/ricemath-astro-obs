# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (the oracle environment of the
ricemath projects; no package is installed for this repository). The gate does not run them; it checks
their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only Python text of the oracle: route O (the defining relations in mpmath at 60 digits; the exponential-atmosphere airmass as `mpmath.quad` of the line integral), route S (an independent mpmath calculation: the chord integral, Chapman's finite integral, bisection roots of the inverse relations, the cgs AB definition, `mpmath.diff`, `mpmath.lu_solve`, the vector geometry of the sphere, `mpmath.findroot` for the zero of `J1`) and route X (numpy float64 of the textbook forms, `scipy.integrate.quad`, `numpy.polyfit`). |
| `gen_fixtures.py` | The grids, the input error rows, the condition scales and the tolerance factors. Writes `values.tsv`, `values_f32.tsv` and `MANIFEST`. It stops when routes O and S differ. |

Run from the repository root (about 1 minute):

```
nice -n 10 <python with mpmath, numpy, scipy> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate fails until
the generator is run again. Function rows do not run it and do not edit this directory.
