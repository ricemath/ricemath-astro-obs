function [out, err] = extinction_from_optical_depth(optical_depth)
    % extinction_from_optical_depth  Extinction from optical depth (C: rm_astroobs_extinction_from_optical_depth).
    % Usage: out = ricemath.astroobs.extinction_from_optical_depth(optical_depth)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: magnitudes per airmass.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_astroobs_call(nargout, 'extinction_from_optical_depth', optical_depth);
end
