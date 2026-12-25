function varargout = vacuum_wavelength_from_air(set, air_wavelength)
    % vacuum_wavelength_from_air  Vacuum wavelength from air (C: rm_astroobs_vacuum_wavelength_from_air).
    % Usage: out = ricemath.astroobs.vacuum_wavelength_from_air(set, air_wavelength)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: angstrom.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('vacuum_wavelength_from_air', set, air_wavelength);
end
