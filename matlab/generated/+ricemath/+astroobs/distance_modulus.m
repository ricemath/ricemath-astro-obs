function varargout = distance_modulus(distance_pc)
    % distance_modulus  Distance modulus (C: rm_astroobs_distance_modulus).
    % Usage: out = ricemath.astroobs.distance_modulus(distance_pc)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: magnitudes.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('distance_modulus', distance_pc);
end
