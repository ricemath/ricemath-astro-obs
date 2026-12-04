function out = size_from_angle(angle, focal_length)
    % size_from_angle  Size from angle (C function rm_astroobs_size_from_angle).
    %
    %   out = ricemath.astroobs.size_from_angle(angle, focal_length)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: angle, focal_length. Units follow the C header: result in the focal length unit (angle in radians).
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('size_from_angle', angle, focal_length);
end
