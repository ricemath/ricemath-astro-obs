"""Flux density form (gradient as in src/fluxdensity.rs)."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from add_forms import INF, apply

apply("Flux_Density", [
    ("st_magnitude", ["flux_density"], [("0.0", INF)], "",
     ["-2.5 / (Flux_Density.Value * Ln_10)"]),
])
