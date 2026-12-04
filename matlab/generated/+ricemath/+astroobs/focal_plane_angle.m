function out = focal_plane_angle(offset, focal_length)
    % focal_plane_angle  Focal plane angle (C function rm_astroobs_focal_plane_angle).
    %
    %   out = ricemath.astroobs.focal_plane_angle(offset, focal_length)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: offset, focal_length. Units follow the C header: result in radians (offset and focal length in the same unit).
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('focal_plane_angle', offset, focal_length);
end
