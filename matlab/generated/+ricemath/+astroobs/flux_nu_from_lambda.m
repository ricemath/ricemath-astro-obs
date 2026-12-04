function out = flux_nu_from_lambda(flux_density, wavelength)
    % flux_nu_from_lambda  Flux nu from lambda (C function rm_astroobs_flux_nu_from_lambda).
    %
    %   out = ricemath.astroobs.flux_nu_from_lambda(flux_density, wavelength)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Units follow the C header; the result is in:
    % Jy.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('flux_nu_from_lambda', flux_density, wavelength);
end
