function [out, err] = distance_from_modulus(modulus)
    % distance_from_modulus  Distance from modulus (C: rm_astroobs_distance_from_modulus).
    % Usage: out = ricemath.astroobs.distance_from_modulus(modulus)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: parsecs.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_astroobs_call(nargout, 'distance_from_modulus', modulus);
end
