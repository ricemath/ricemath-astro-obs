function varargout = focal_plane_angle(offset, focal_length)
    % focal_plane_angle  Focal plane angle (C: rm_astroobs_focal_plane_angle).
    % Usage: out = ricemath.astroobs.focal_plane_angle(offset, focal_length)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: radians (offset and focal length in the same unit).; single input gives single output.
    % Measured: pass a scalar struct with value and std_dev for any input;
    % the output is then a struct with value, std_dev, gradient and unavailable.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('focal_plane_angle', offset, focal_length);
end
