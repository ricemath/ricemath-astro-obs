function varargout = ozone_optical_depth_from_table(wavelengths, cross_sections, wavelength, dobson)
    % ozone_optical_depth_from_table  Ozone optical depth from table (C: rm_astroobs_ozone_optical_depth_from_table).
    % Usage: out = ricemath.astroobs.ozone_optical_depth_from_table(wavelengths, cross_sections, wavelength, dobson)
    % Inputs: two real row or column vectors, then real scalar query and optional column. Angles are radians; other units follow the C header.
    % Outputs: Result: dimensionless (cross sections in cm^2 per molecule, ozone column in Dobson units).; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('ozone_optical_depth_from_table', wavelengths, cross_sections, wavelength, dobson);
end
