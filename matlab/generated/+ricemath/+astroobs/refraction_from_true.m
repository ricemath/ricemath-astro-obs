function [out, err] = refraction_from_true(true_zenith, index)
    % refraction_from_true  Refraction from true (C: rm_astroobs_refraction_from_true).
    % Usage: out = ricemath.astroobs.refraction_from_true(true_zenith, index)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: radians.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_astroobs_call(nargout, 'refraction_from_true', true_zenith, index);
end
