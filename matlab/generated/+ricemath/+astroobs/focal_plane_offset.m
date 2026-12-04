function out = focal_plane_offset(angle, focal_length)
    % focal_plane_offset  Focal plane offset (C function rm_astroobs_focal_plane_offset).
    %
    %   out = ricemath.astroobs.focal_plane_offset(angle, focal_length)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: angle, focal_length. Units follow the C header: result in the focal length unit (angle in radians).
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('focal_plane_offset', angle, focal_length);
end
