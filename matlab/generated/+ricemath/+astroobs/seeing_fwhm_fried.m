function varargout = seeing_fwhm_fried(wavelength, r0)
    % seeing_fwhm_fried  Seeing fwhm fried (C: rm_astroobs_seeing_fwhm_fried).
    % Usage: out = ricemath.astroobs.seeing_fwhm_fried(wavelength, r0)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: radians (wavelength and r0 in the same length unit).; single input gives single output.
    % Measured: pass a scalar struct with value and std_dev for any input;
    % the output is then a struct with value, std_dev, gradient and unavailable.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('seeing_fwhm_fried', wavelength, r0);
end
