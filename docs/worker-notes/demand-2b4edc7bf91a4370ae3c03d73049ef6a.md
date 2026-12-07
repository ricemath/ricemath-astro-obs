# Worker notes: ASTROOBS-PYTHON-PYO3-PYRMASTROOBS-2

Plan: add every public function (f64 and f32) of the ctypes table to python/pyo3/src as pyfunctions,
built by a macro from the same core calls the C API uses; slices through the buffer protocol
(PyBuffer, no numpy, no unsafe); GIL released around the math. __init__.py imports _native_pyo3
when present, else ctypes. Parity test in python/tests/test_pyo3_parity.py (plain pytest: the
project has no pytest-bdd). Stubs stay valid since names and signatures are the same.

- Read package, lib.rs, errors; next: read capi to mirror core calls and error details.
- Wrote python/pyo3/src/functions.rs (106 pyfunctions by macro, PyBuffer then sequence fallback,
  py.detach, catch_unwind -> PanicError), moved Kind/LineFit/LibraryNotFoundError to _types.py.
- __init__.py picks pyo3 then ctypes (BACKEND); parity test + feature; gate step runs it.
- cargo is not on this shell PATH (direct calls need approval); running tools/gate.sh instead.
- Gate 1 failed at lint standard v1: noqa and #![expect(too_many_arguments)] are not allowed.
  Fixed: explicit exception tuple, literal subprocess args, and the six 8-parameter functions
  bind (*args, **kwargs) by hand with a text_signature. Rerunning the gate.
- Gate 2: test_example/test_part1 treat __all__ as the documented API; BACKEND left out of __all__.
- Gate 3: GATE GREEN; pyo3 step 14 passed in 0.20 s (8 parity + 6 errors). Done.
- Stray file .git-msg/msg.txt (a commit-message draft) was created by mistake; rm is not allowed
  for workers, so the launcher or a reviewer should drop it.
- 2026-12-07T20:35:02Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: .git-msg/msg.txt, docs/python.md, docs/worker-notes/demand-2b4edc7bf91a4370ae3c03d73049ef6a.md, python/pyo3/src/functions.rs, python/pyo3/src/lib.rs, python/pyrmastroobs/__init__.py, python/pyrmastroobs/__init__.pyi, python/pyrmastroobs/_errors.py, python/pyrmastroobs/_functions.py, python/pyrmastroobs/_native.py, python/pyrmastroobs/_types.py, python/tests/features/pyo3_parity.feature.
- 2026-12-07T20:36:03Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: .git-msg/msg.txt, docs/python.md, docs/worker-notes/demand-2b4edc7bf91a4370ae3c03d73049ef6a.md, python/pyo3/src/functions.rs, python/pyo3/src/lib.rs, python/pyrmastroobs/__init__.py, python/pyrmastroobs/__init__.pyi, python/pyrmastroobs/_errors.py, python/pyrmastroobs/_functions.py, python/pyrmastroobs/_native.py, python/pyrmastroobs/_types.py, python/tests/features/pyo3_parity.feature.
- 2026-12-07T20:37:34Z launcher: no commit for 60 s; 514 s elapsed. Files changed so far: .git-msg/msg.txt, docs/python.md, docs/worker-notes/demand-2b4edc7bf91a4370ae3c03d73049ef6a.md, python/pyo3/src/functions.rs, python/pyo3/src/lib.rs, python/pyrmastroobs/__init__.py, python/pyrmastroobs/__init__.pyi, python/pyrmastroobs/_errors.py, python/pyrmastroobs/_functions.py, python/pyrmastroobs/_native.py, python/pyrmastroobs/_types.py, python/tests/features/pyo3_parity.feature.
