function varargout = hour_angle_at_zenith_distance(zenith, declination, latitude)
    % hour_angle_at_zenith_distance  Hour angle at zenith distance (C: rm_astroobs_hour_angle_at_zenith_distance).
    % Usage: out = ricemath.astroobs.hour_angle_at_zenith_distance(zenith, declination, latitude)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: radians.; single input gives single output.
    % Measured: pass a scalar struct with value and std_dev for any input;
    % the output is then a struct with value, std_dev, gradient and unavailable.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('hour_angle_at_zenith_distance', zenith, declination, latitude);
end
