function out = airmass_spherical(zenith, radius_ratio)
    % airmass_spherical  Airmass spherical (C function rm_astroobs_airmass_spherical).
    %
    %   out = ricemath.astroobs.airmass_spherical(zenith, radius_ratio)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: zenith, radius_ratio. Units follow the C header: result in dimensionless.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('airmass_spherical', zenith, radius_ratio);
end
