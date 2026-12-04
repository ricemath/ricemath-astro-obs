function out = diffraction_limit(wavelength, aperture)
    % diffraction_limit  Diffraction limit (C function rm_astroobs_diffraction_limit).
    %
    %   out = ricemath.astroobs.diffraction_limit(wavelength, aperture)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: wavelength, aperture. Units follow the C header: result in radians (wavelength and aperture in the same unit).
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('diffraction_limit', wavelength, aperture);
end
