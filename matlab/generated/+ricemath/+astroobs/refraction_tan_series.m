function [out, err] = refraction_tan_series(apparent_zenith, a, b)
    % refraction_tan_series  Refraction tan series (C: rm_astroobs_refraction_tan_series).
    % Usage: out = ricemath.astroobs.refraction_tan_series(apparent_zenith, a, b)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: radians.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_astroobs_call(nargout, 'refraction_tan_series', apparent_zenith, a, b);
end
