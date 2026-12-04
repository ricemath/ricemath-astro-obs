function out = differential_refraction(true_zenith, index_1, index_2)
    % differential_refraction  Differential refraction (C function rm_astroobs_differential_refraction).
    %
    %   out = ricemath.astroobs.differential_refraction(true_zenith, index_1, index_2)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: true_zenith, index_1, index_2. Units follow the C header: result in radians.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('differential_refraction', true_zenith, index_1, index_2);
end
