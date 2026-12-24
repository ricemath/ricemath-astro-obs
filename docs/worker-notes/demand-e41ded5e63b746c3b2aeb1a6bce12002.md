Plan: add python/pyrmathastroobs/_uncertain.py (plain-first wrapper; falls to the uncertain path only after the plain call meets a non-number; calls C _propagate with injectable lib).
Result type Measured-like fields come from the C note: near_limit gives NearLimitWarning, unavailable gives None field plus reason.
Tests: plain pytest (project has no pytest-bdd, per project rules) in tests/test_bdd_astroobs_python_uncertainty.py with a fake lib double; feature file documents the scenarios.
Stubs: plain-first overloads in __init__.pyi. Batch functions reject uncertain elements with TypeError.
