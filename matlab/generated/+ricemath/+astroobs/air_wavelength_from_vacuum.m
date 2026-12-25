function varargout = air_wavelength_from_vacuum(set, vacuum_wavelength)
    % air_wavelength_from_vacuum  Air wavelength from vacuum (C: rm_astroobs_air_wavelength_from_vacuum).
    % Usage: out = ricemath.astroobs.air_wavelength_from_vacuum(set, vacuum_wavelength)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: angstrom.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('air_wavelength_from_vacuum', set, vacuum_wavelength);
end
