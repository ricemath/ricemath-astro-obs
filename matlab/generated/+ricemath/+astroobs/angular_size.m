function varargout = angular_size(size, focal_length)
    % angular_size  Angular size (C: rm_astroobs_angular_size).
    % Usage: out = ricemath.astroobs.angular_size(size, focal_length)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: radians (size and focal length in the same unit).; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('angular_size', size, focal_length);
end
