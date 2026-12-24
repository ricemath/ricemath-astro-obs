function varargout = refraction_tan_series(apparent_zenith, a, b)
    % refraction_tan_series  Refraction tan series (C: rm_astroobs_refraction_tan_series).
    % Usage: out = ricemath.astroobs.refraction_tan_series(apparent_zenith, a, b)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: radians.; single input gives single output.
    % Measured: pass a scalar struct with value and std_dev for any input;
    % the output is then a struct with value, std_dev, gradient and unavailable.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('refraction_tan_series', apparent_zenith, a, b);
end
