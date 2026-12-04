function out = extra_atmospheric_magnitude(magnitude, coefficient, airmass)
    % extra_atmospheric_magnitude  Extra atmospheric magnitude (C: rm_astroobs_extra_atmospheric_magnitude).
    % Usage: out = ricemath.astroobs.extra_atmospheric_magnitude(magnitude, coefficient, airmass)
    % Inputs: real double or single arrays; scalars broadcast and keep array shape. Angles are radians; other units follow the C header.
    % Outputs: Result: magnitudes.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('extra_atmospheric_magnitude', magnitude, coefficient, airmass);
end
