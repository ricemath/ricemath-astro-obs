function out = magnitude_error_from_snr(snr)
    % magnitude_error_from_snr  Magnitude error from snr (C function rm_astroobs_magnitude_error_from_snr).
    %
    %   out = ricemath.astroobs.magnitude_error_from_snr(snr)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Units follow the C header; the result is in:
    % magnitudes.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('magnitude_error_from_snr', snr);
end
