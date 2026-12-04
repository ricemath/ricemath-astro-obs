function out = zenith_distance(hour_angle, declination, latitude)
    % zenith_distance  Zenith distance (C function rm_astroobs_zenith_distance).
    %
    %   out = ricemath.astroobs.zenith_distance(hour_angle, declination, latitude)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: hour_angle, declination, latitude. Units follow the C header: result in radians.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('zenith_distance', hour_angle, declination, latitude);
end
