function [out, err] = optical_depth_power_law(tau_ref, wavelength, wavelength_ref, exponent)
    % optical_depth_power_law  Optical depth power law (C: rm_astroobs_optical_depth_power_law).
    % Usage: out = ricemath.astroobs.optical_depth_power_law(tau_ref, wavelength, wavelength_ref, exponent)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: dimensionless.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_astroobs_call(nargout, 'optical_depth_power_law', tau_ref, wavelength, wavelength_ref, exponent);
end
