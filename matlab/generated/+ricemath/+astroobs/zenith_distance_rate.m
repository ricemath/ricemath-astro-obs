function [out, err] = zenith_distance_rate(hour_angle, declination, latitude)
    % zenith_distance_rate  Zenith distance rate (C: rm_astroobs_zenith_distance_rate).
    % Usage: out = ricemath.astroobs.zenith_distance_rate(hour_angle, declination, latitude)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: radians per radian of hour angle.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_astroobs_call(nargout, 'zenith_distance_rate', hour_angle, declination, latitude);
end
