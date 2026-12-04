function out = hour_angle_at_zenith_distance(zenith, declination, latitude)
    % hour_angle_at_zenith_distance  Hour angle at zenith distance (C function rm_astroobs_hour_angle_at_zenith_distance).
    %
    %   out = ricemath.astroobs.hour_angle_at_zenith_distance(zenith, declination, latitude)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: zenith, declination, latitude. Units follow the C header: result in radians.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('hour_angle_at_zenith_distance', zenith, declination, latitude);
end
