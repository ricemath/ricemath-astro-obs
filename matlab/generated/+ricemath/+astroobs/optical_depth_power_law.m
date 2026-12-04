function out = optical_depth_power_law(tau_ref, wavelength, wavelength_ref, exponent)
    % optical_depth_power_law  Optical depth power law (C: rm_astroobs_optical_depth_power_law).
    % Usage: out = ricemath.astroobs.optical_depth_power_law(tau_ref, wavelength, wavelength_ref, exponent)
    % Inputs: real double or single arrays; scalars broadcast and keep array shape. Angles are radians; other units follow the C header.
    % Outputs: Result: dimensionless.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('optical_depth_power_law', tau_ref, wavelength, wavelength_ref, exponent);
end
