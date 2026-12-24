function varargout = size_from_angle(angle, focal_length)
    % size_from_angle  Size from angle (C: rm_astroobs_size_from_angle).
    % Usage: out = ricemath.astroobs.size_from_angle(angle, focal_length)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: the focal length unit (angle in radians).; single input gives single output.
    % Measured: pass a scalar struct with value and std_dev for any input;
    % the output is then a struct with value, std_dev, gradient and unavailable.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('size_from_angle', angle, focal_length);
end
