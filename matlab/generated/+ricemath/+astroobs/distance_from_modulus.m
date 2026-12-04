function out = distance_from_modulus(modulus)
    % distance_from_modulus  Distance from modulus (C function rm_astroobs_distance_from_modulus).
    %
    %   out = ricemath.astroobs.distance_from_modulus(modulus)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: modulus. Units follow the C header: result in parsecs.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('distance_from_modulus', modulus);
end
