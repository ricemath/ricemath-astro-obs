function varargout = magnitude_total(magnitudes)
    % magnitude_total  Magnitude total (C: rm_astroobs_magnitude_total).
    % Usage: out = ricemath.astroobs.magnitude_total(magnitudes)
    % Inputs: real full double/single row or column vectors; no scalar broadcast. Angles are radians; other units follow the C header.
    % Outputs: Result: Combined magnitude in magnitudes.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('magnitude_total', magnitudes);
end
