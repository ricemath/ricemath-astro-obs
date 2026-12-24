function varargout = plate_scale(focal_length)
    % plate_scale  Plate scale (C: rm_astroobs_plate_scale).
    % Usage: out = ricemath.astroobs.plate_scale(focal_length)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: radians per length unit.; single input gives single output.
    % Measured: pass a scalar struct with value and std_dev for any input;
    % the output is then a struct with value, std_dev, gradient and unavailable.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('plate_scale', focal_length);
end
