function [out, err] = ab_magnitude(flux_density)
    % ab_magnitude  Ab magnitude (C: rm_astroobs_ab_magnitude).
    % Usage: out = ricemath.astroobs.ab_magnitude(flux_density)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: magnitudes (flux density in Jy).; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_astroobs_call(nargout, 'ab_magnitude', flux_density);
end
