function out = flux_density_from_ab(magnitude)
    % flux_density_from_ab  Flux density from ab (C function rm_astroobs_flux_density_from_ab).
    %
    %   out = ricemath.astroobs.flux_density_from_ab(magnitude)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: magnitude. Units follow the C header: result in Jy.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('flux_density_from_ab', magnitude);
end
