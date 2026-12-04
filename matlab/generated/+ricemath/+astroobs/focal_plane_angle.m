function [out, err] = focal_plane_angle(offset, focal_length)
    % focal_plane_angle  Focal plane angle (C: rm_astroobs_focal_plane_angle).
    % Usage: out = ricemath.astroobs.focal_plane_angle(offset, focal_length)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: radians (offset and focal length in the same unit).; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_astroobs_call(nargout, 'focal_plane_angle', offset, focal_length);
end
