# pyrmastroobs

Observational astronomy for Python: airmass, refraction, extinction, magnitudes, CCD
signal-to-noise, plate scale and horizon geometry. The Rust library ricemath-astro-obs computes
every result; the package calls its C library through ctypes, in f64 and f32.

```sh
pip install pyrmastroobs
```

```python
import pyrmastroobs

print(pyrmastroobs.airmass_plane_parallel(0.5))
```

The wheel holds the C library in `pyrmastroobs/_lib/`. To use another build, set
`RICEMATH_ASTRO_OBS_LIB` to the path of the shared library before the import.

Source, guide and licence: https://github.com/ricemath/ricemath-astro-obs-rust
(`docs/python.md`). Licence: MIT OR Apache-2.0.
