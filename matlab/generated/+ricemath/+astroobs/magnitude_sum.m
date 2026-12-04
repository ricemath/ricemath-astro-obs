function out = magnitude_sum(magnitude_1, magnitude_2)
    % magnitude_sum  Magnitude sum (C: rm_astroobs_magnitude_sum).
    % Usage: out = ricemath.astroobs.magnitude_sum(magnitude_1, magnitude_2)
    % Inputs: real double or single arrays; scalars broadcast and keep array shape. Angles are radians; other units follow the C header.
    % Outputs: Result: magnitudes.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('magnitude_sum', magnitude_1, magnitude_2);
end
