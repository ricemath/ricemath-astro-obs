function out = ab_magnitude(flux_density)
    % ab_magnitude  Ab magnitude (C function rm_astroobs_ab_magnitude).
    %
    %   out = ricemath.astroobs.ab_magnitude(flux_density)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Units follow the C header; the result is in:
    % magnitudes.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('ab_magnitude', flux_density);
end
