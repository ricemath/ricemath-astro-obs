function varargout = dust_extinction_coefficient(curve, wavelength_um, r_v)
    % dust_extinction_coefficient  Dust extinction coefficient (C: rm_astroobs_dust_extinction_coefficient).
    % Usage: out = ricemath.astroobs.dust_extinction_coefficient(curve, wavelength_um, r_v)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: dimensionless (wavelength in micrometre).; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('dust_extinction_coefficient', curve, wavelength_um, r_v);
end
