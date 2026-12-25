function varargout = air_refractivity(set, vacuum_wavelength)
    % air_refractivity  Air refractivity (C: rm_astroobs_air_refractivity).
    % Usage: out = ricemath.astroobs.air_refractivity(set, vacuum_wavelength)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: dimensionless (vacuum wavelength in angstrom).; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('air_refractivity', set, vacuum_wavelength);
end
