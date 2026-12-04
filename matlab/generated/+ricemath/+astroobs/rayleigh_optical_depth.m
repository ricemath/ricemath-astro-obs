function out = rayleigh_optical_depth(tau_ref, wavelength, wavelength_ref, pressure, pressure_ref)
    % rayleigh_optical_depth  Rayleigh optical depth (C function rm_astroobs_rayleigh_optical_depth).
    %
    %   out = ricemath.astroobs.rayleigh_optical_depth(tau_ref, wavelength, wavelength_ref, pressure, pressure_ref)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: tau_ref, wavelength, wavelength_ref, pressure, pressure_ref. Units follow the C header: result in dimensionless.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('rayleigh_optical_depth', tau_ref, wavelength, wavelength_ref, pressure, pressure_ref);
end
