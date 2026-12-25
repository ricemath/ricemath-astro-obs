"""Forms of magnitude, extinction, ozone and platescale (gradients as in src/*.rs)."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from add_forms import INF, apply

NEG = f"-{INF}"
FREE = (NEG, INF)
POS = ("0.0", INF)

apply("Magnitude", [
    ("magnitude_from_flux_ratio", ["ratio"], [POS], "",
     ["-2.5 / (Ratio.Value * U_Ln_10)"]),
    ("magnitude_sum", ["magnitude_1", "magnitude_2"], [FREE, FREE],
     "      C  : constant Real := 0.4 * U_Ln_10;\n"
     "      D  : constant Real := C * (Magnitude_1.Value - Magnitude_2.Value);\n",
     ["1.0 / (1.0 + Fns.Exp (D))", "1.0 / (1.0 + Fns.Exp (-D))"]),
    ("magnitude_per_pixel", ["surface_brightness", "pixel_area"], [FREE, POS], "",
     ["1.0", "-2.5 / (Pixel_Area.Value * U_Ln_10)"]),
    ("surface_brightness", ["magnitude", "pixel_area"], [FREE, POS], "",
     ["1.0", "2.5 / (Pixel_Area.Value * U_Ln_10)"]),
])

apply("Extinction", [
    ("observed_magnitude", ["magnitude", "coefficient", "airmass"], [FREE, FREE, POS], "",
     ["1.0", "Airmass.Value", "Coefficient.Value"]),
    ("transmission", ["optical_depth", "airmass"], [POS, POS], "",
     ["-Airmass.Value * X", "-Optical_Depth.Value * X"]),
    ("optical_depth_from_extinction", ["coefficient"], [FREE], "",
     ["0.4 * Ln_10"]),
    ("optical_depth_power_law", ["tau_ref", "wavelength", "wavelength_ref", "exponent"],
     [POS, POS, POS, FREE],
     "      L : constant Real := Fns.Log (Wavelength.Value / Wavelength_Ref.Value);\n",
     ["Fns.Exp (-(Exponent.Value * L))", "-Exponent.Value * X / Wavelength.Value",
      "Exponent.Value * X / Wavelength_Ref.Value", "-L * X"]),
    ("rayleigh_optical_depth",
     ["tau_ref", "wavelength", "wavelength_ref", "pressure", "pressure_ref"],
     [POS, POS, POS, POS, POS],
     "      R  : constant Real := Wavelength_Ref.Value / Wavelength.Value;\n"
     "      R4 : constant Real := (R * R) * (R * R);\n",
     ["(Pressure.Value / Pressure_Ref.Value) * R4", "-4.0 * X / Wavelength.Value",
      "4.0 * X / Wavelength_Ref.Value", "Tau_Ref.Value * R4 / Pressure_Ref.Value",
      "-X / Pressure_Ref.Value"]),
])

apply("Platescale", [
    ("plate_scale", ["focal_length"], [POS],
     "", ["-1.0 / (Focal_Length.Value * Focal_Length.Value)"]),
    ("size_from_angle", ["angle", "focal_length"], [("0.0", "Pi"), POS],
     "      T : constant Real := Fns.Tan (Angle.Value * 0.5);\n",
     ["Focal_Length.Value * (1.0 + T * T)", "2.0 * T"]),
])
