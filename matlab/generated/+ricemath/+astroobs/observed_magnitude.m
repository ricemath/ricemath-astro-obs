function out = observed_magnitude(magnitude, coefficient, airmass)
    % observed_magnitude  Observed magnitude (C: rm_astroobs_observed_magnitude).
    % Usage: out = ricemath.astroobs.observed_magnitude(magnitude, coefficient, airmass)
    % Inputs: real double or single arrays; scalars broadcast and keep array shape. Angles are radians; other units follow the C header.
    % Outputs: Result: magnitudes.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('observed_magnitude', magnitude, coefficient, airmass);
end
