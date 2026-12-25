"""Ozone forms (gradients as in src/ozone.rs)."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from add_forms import INF, apply

POS = ("0.0", INF)
apply("Ozone", [
    ("ozone_column_from_dobson", ["dobson"], [POS], "", ["Dobson_Unit"]),
    ("ozone_optical_depth", ["cross_section", "dobson"], [POS, POS], "",
     ["Dobson.Value * Dobson_Unit", "Cross_Section.Value * Dobson_Unit"]),
    ("ozone_extinction_magnitude", ["optical_depth", "airmass"], [POS, ("1.0", INF)],
     "      K : constant Real := 2.5 * Log10_E;\n",
     ["K * Airmass.Value", "K * Optical_Depth.Value"]),
])
