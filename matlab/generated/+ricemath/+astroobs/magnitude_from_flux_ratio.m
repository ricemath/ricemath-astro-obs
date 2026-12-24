function varargout = magnitude_from_flux_ratio(ratio)
    % magnitude_from_flux_ratio  Magnitude from flux ratio (C: rm_astroobs_magnitude_from_flux_ratio).
    % Usage: out = ricemath.astroobs.magnitude_from_flux_ratio(ratio)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: magnitudes.; single input gives single output.
    % Measured: pass a scalar struct with value and std_dev for any input;
    % the output is then a struct with value, std_dev, gradient and unavailable.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('magnitude_from_flux_ratio', ratio);
end
