function out = angstrom_exponent(tau_1, wavelength_1, tau_2, wavelength_2)
    % angstrom_exponent  Angstrom exponent (C function rm_astroobs_angstrom_exponent).
    %
    %   out = ricemath.astroobs.angstrom_exponent(tau_1, wavelength_1, tau_2, wavelength_2)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: tau_1, wavelength_1, tau_2, wavelength_2. Units follow the C header: result in dimensionless.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('angstrom_exponent', tau_1, wavelength_1, tau_2, wavelength_2);
end
