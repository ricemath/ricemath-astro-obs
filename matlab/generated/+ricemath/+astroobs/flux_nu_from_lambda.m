function varargout = flux_nu_from_lambda(flux_density, wavelength)
    % flux_nu_from_lambda  Flux nu from lambda (C: rm_astroobs_flux_nu_from_lambda).
    % Usage: out = ricemath.astroobs.flux_nu_from_lambda(flux_density, wavelength)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: Jy (input in erg s^-1 cm^-2 A^-1, wavelength in angstrom).; single input gives single output.
    % Measured: pass a scalar struct with value and std_dev for any input;
    % the output is then a struct with value, std_dev, gradient and unavailable.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('flux_nu_from_lambda', flux_density, wavelength);
end
