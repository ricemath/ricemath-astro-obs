function out = flux_ratio_from_magnitude(magnitude_difference)
    % flux_ratio_from_magnitude  Flux ratio from magnitude (C function rm_astroobs_flux_ratio_from_magnitude).
    %
    %   out = ricemath.astroobs.flux_ratio_from_magnitude(magnitude_difference)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: magnitude_difference. Units follow the C header: result in dimensionless.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('flux_ratio_from_magnitude', magnitude_difference);
end
