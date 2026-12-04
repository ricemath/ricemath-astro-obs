function varargout = observed_magnitude(magnitude, coefficient, airmass)
    % observed_magnitude  Observed magnitude (C: rm_astroobs_observed_magnitude).
    % Usage: out = ricemath.astroobs.observed_magnitude(magnitude, coefficient, airmass)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: magnitudes.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('observed_magnitude', magnitude, coefficient, airmass);
end
