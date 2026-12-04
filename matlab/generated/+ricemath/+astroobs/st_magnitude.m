function [out, err] = st_magnitude(flux_density)
    % st_magnitude  St magnitude (C: rm_astroobs_st_magnitude).
    % Usage: out = ricemath.astroobs.st_magnitude(flux_density)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: magnitudes (flux density in erg s^-1 cm^-2 A^-1).; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_astroobs_call(nargout, 'st_magnitude', flux_density);
end
