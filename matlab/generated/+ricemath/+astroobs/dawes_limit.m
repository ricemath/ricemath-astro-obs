function varargout = dawes_limit(aperture)
    % dawes_limit  Dawes limit (C: rm_astroobs_dawes_limit).
    % Usage: out = ricemath.astroobs.dawes_limit(aperture)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: radians (aperture in millimetres).; single input gives single output.
    % Measured: pass a scalar struct with value and std_dev for any input;
    % the output is then a struct with value, std_dev, gradient and unavailable.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('dawes_limit', aperture);
end
