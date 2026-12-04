function out = distance_modulus(distance_pc)
    % distance_modulus  Distance modulus (C function rm_astroobs_distance_modulus).
    %
    %   out = ricemath.astroobs.distance_modulus(distance_pc)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: distance_pc. Units follow the C header: result in magnitudes.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('distance_modulus', distance_pc);
end
