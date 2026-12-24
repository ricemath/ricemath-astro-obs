function varargout = extra_atmospheric_magnitude(magnitude, coefficient, airmass)
    % extra_atmospheric_magnitude  Extra atmospheric magnitude (C: rm_astroobs_extra_atmospheric_magnitude).
    % Usage: out = ricemath.astroobs.extra_atmospheric_magnitude(magnitude, coefficient, airmass)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: magnitudes.; single input gives single output.
    % Measured: pass a scalar struct with value and std_dev for any input;
    % the output is then a struct with value, std_dev, gradient and unavailable.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('extra_atmospheric_magnitude', magnitude, coefficient, airmass);
end
