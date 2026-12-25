function varargout = velocity_from_wavelength(convention, wavelength, rest_wavelength)
    % velocity_from_wavelength  Velocity from wavelength (C: rm_astroobs_velocity_from_wavelength).
    % Usage: out = ricemath.astroobs.velocity_from_wavelength(convention, wavelength, rest_wavelength)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: km/s (wavelengths in angstrom).; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('velocity_from_wavelength', convention, wavelength, rest_wavelength);
end
