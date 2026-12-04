function varargout = diffraction_limit(wavelength, aperture)
    % diffraction_limit  Diffraction limit (C: rm_astroobs_diffraction_limit).
    % Usage: out = ricemath.astroobs.diffraction_limit(wavelength, aperture)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: radians (wavelength and aperture in the same unit).; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('diffraction_limit', wavelength, aperture);
end
