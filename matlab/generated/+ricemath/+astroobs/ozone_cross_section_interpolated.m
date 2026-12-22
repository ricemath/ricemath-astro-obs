function varargout = ozone_cross_section_interpolated(wavelengths, cross_sections, wavelength)
    % ozone_cross_section_interpolated  Ozone cross section interpolated (C: rm_astroobs_ozone_cross_section_interpolated).
    % Usage: out = ricemath.astroobs.ozone_cross_section_interpolated(wavelengths, cross_sections, wavelength)
    % Inputs: two real row or column vectors, then real scalar query and optional column. Angles are radians; other units follow the C header.
    % Outputs: Result: cm^2 per molecule (wavelengths in any one unit, the same as the query).; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('ozone_cross_section_interpolated', wavelengths, cross_sections, wavelength);
end
