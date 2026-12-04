function out = refraction_tan_series(apparent_zenith, a, b)
    % refraction_tan_series  Refraction tan series (C function rm_astroobs_refraction_tan_series).
    %
    %   out = ricemath.astroobs.refraction_tan_series(apparent_zenith, a, b)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: apparent_zenith, a, b. Units follow the C header: result in radians.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('refraction_tan_series', apparent_zenith, a, b);
end
