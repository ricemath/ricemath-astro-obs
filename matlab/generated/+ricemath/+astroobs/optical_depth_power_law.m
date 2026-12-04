function out = optical_depth_power_law(tau_ref, wavelength, wavelength_ref, exponent)
    % optical_depth_power_law  Optical depth power law (C function rm_astroobs_optical_depth_power_law).
    %
    %   out = ricemath.astroobs.optical_depth_power_law(tau_ref, wavelength, wavelength_ref, exponent)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: tau_ref, wavelength, wavelength_ref, exponent. Units follow the C header: result in dimensionless.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('optical_depth_power_law', tau_ref, wavelength, wavelength_ref, exponent);
end
