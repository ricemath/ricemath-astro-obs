function out = flux_lambda_from_nu(flux_density, wavelength)
    % flux_lambda_from_nu  Flux lambda from nu (C function rm_astroobs_flux_lambda_from_nu).
    %
    %   out = ricemath.astroobs.flux_lambda_from_nu(flux_density, wavelength)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: flux_density, wavelength. Units follow the C header: result in erg s^-1 cm^-2 A^-1 (input in Jy, wavelength in angstrom).
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('flux_lambda_from_nu', flux_density, wavelength);
end
