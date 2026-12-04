function out = rayleigh_optical_depth(tau_ref, wavelength, wavelength_ref, pressure, pressure_ref)
    % rayleigh_optical_depth  Rayleigh optical depth (C: rm_astroobs_rayleigh_optical_depth).
    % Usage: out = ricemath.astroobs.rayleigh_optical_depth(tau_ref, wavelength, wavelength_ref, pressure, pressure_ref)
    % Inputs: real double or single arrays; scalars broadcast and keep array shape. Angles are radians; other units follow the C header.
    % Outputs: Result: dimensionless.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('rayleigh_optical_depth', tau_ref, wavelength, wavelength_ref, pressure, pressure_ref);
end
