function out = zenith_distance_rate(hour_angle, declination, latitude)
    % zenith_distance_rate  Zenith distance rate (C function rm_astroobs_zenith_distance_rate).
    %
    %   out = ricemath.astroobs.zenith_distance_rate(hour_angle, declination, latitude)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: hour_angle, declination, latitude. Units follow the C header: result in radians per radian of hour angle.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('zenith_distance_rate', hour_angle, declination, latitude);
end
