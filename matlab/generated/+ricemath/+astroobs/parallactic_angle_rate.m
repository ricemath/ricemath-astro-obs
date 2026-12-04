function out = parallactic_angle_rate(hour_angle, declination, latitude)
    % parallactic_angle_rate  Parallactic angle rate (C function rm_astroobs_parallactic_angle_rate).
    %
    %   out = ricemath.astroobs.parallactic_angle_rate(hour_angle, declination, latitude)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: hour_angle, declination, latitude. Units follow the C header: result in radians per radian of hour angle.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('parallactic_angle_rate', hour_angle, declination, latitude);
end
