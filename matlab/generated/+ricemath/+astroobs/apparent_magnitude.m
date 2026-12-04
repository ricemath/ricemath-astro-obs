function out = apparent_magnitude(absolute, distance_pc)
    % apparent_magnitude  Apparent magnitude (C: rm_astroobs_apparent_magnitude).
    % Usage: out = ricemath.astroobs.apparent_magnitude(absolute, distance_pc)
    % Inputs: real double or single arrays; scalars broadcast and keep array shape. Angles are radians; other units follow the C header.
    % Outputs: Result: magnitudes.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('apparent_magnitude', absolute, distance_pc);
end
