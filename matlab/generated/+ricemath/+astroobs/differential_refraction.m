function [out, err] = differential_refraction(true_zenith, index_1, index_2)
    % differential_refraction  Differential refraction (C: rm_astroobs_differential_refraction).
    % Usage: out = ricemath.astroobs.differential_refraction(true_zenith, index_1, index_2)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: radians.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_astroobs_call(nargout, 'differential_refraction', true_zenith, index_1, index_2);
end
