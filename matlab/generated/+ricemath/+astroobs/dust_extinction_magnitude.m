function varargout = dust_extinction_magnitude(curve, wavelength_um, r_v, colour_excess)
    % dust_extinction_magnitude  Dust extinction magnitude (C: rm_astroobs_dust_extinction_magnitude).
    % Usage: out = ricemath.astroobs.dust_extinction_magnitude(curve, wavelength_um, r_v, colour_excess)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: magnitudes (wavelength in micrometre).; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('dust_extinction_magnitude', curve, wavelength_um, r_v, colour_excess);
end
