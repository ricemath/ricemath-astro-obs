function varargout = parallactic_angle_rate(hour_angle, declination, latitude)
    % parallactic_angle_rate  Parallactic angle rate (C: rm_astroobs_parallactic_angle_rate).
    % Usage: out = ricemath.astroobs.parallactic_angle_rate(hour_angle, declination, latitude)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: radians per radian of hour angle.; single input gives single output.
    % Measured: pass a scalar struct with value and std_dev for any input;
    % the output is then a struct with value, std_dev, gradient and unavailable.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('parallactic_angle_rate', hour_angle, declination, latitude);
end
