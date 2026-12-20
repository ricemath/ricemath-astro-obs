function varargout = seeing_fwhm_power(fwhm_ref, wavelength, reference_wavelength)
    % seeing_fwhm_power  Seeing fwhm power (C: rm_astroobs_seeing_fwhm_power).
    % Usage: out = ricemath.astroobs.seeing_fwhm_power(fwhm_ref, wavelength, reference_wavelength)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: radians (reference FWHM in radians; the two wavelengths in the same length unit).; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('seeing_fwhm_power', fwhm_ref, wavelength, reference_wavelength);
end
