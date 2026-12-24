function varargout = magnitude_error_from_snr(snr)
    % magnitude_error_from_snr  Magnitude error from snr (C: rm_astroobs_magnitude_error_from_snr).
    % Usage: out = ricemath.astroobs.magnitude_error_from_snr(snr)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: magnitudes.; single input gives single output.
    % Measured: pass a scalar struct with value and std_dev for any input;
    % the output is then a struct with value, std_dev, gradient and unavailable.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('magnitude_error_from_snr', snr);
end
