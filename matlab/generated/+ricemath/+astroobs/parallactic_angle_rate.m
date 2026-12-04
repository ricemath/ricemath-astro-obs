function out = parallactic_angle_rate(hour_angle, declination, latitude)
    % parallactic_angle_rate  Parallactic angle rate (C: rm_astroobs_parallactic_angle_rate).
    % Usage: out = ricemath.astroobs.parallactic_angle_rate(hour_angle, declination, latitude)
    % Inputs: real double or single arrays; scalars broadcast and keep array shape. Angles are radians; other units follow the C header.
    % Outputs: Result: radians per radian of hour angle.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('parallactic_angle_rate', hour_angle, declination, latitude);
end
