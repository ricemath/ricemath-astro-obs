function out = angular_size(size, focal_length)
    % angular_size  Angular size (C function rm_astroobs_angular_size).
    %
    %   out = ricemath.astroobs.angular_size(size, focal_length)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: size, focal_length. Units follow the C header: result in radians (size and focal length in the same unit).
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('angular_size', size, focal_length);
end
