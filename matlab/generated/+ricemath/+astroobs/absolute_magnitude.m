function [out, err] = absolute_magnitude(magnitude, distance_pc)
    % absolute_magnitude  Absolute magnitude (C: rm_astroobs_absolute_magnitude).
    % Usage: out = ricemath.astroobs.absolute_magnitude(magnitude, distance_pc)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: magnitudes.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_astroobs_call(nargout, 'absolute_magnitude', magnitude, distance_pc);
end
