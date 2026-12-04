function out = airmass_spherical(zenith, radius_ratio)
    % airmass_spherical  Airmass spherical (C: rm_astroobs_airmass_spherical).
    % Usage: out = ricemath.astroobs.airmass_spherical(zenith, radius_ratio)
    % Inputs: real double or single arrays; scalars broadcast and keep array shape. Angles are radians; other units follow the C header.
    % Outputs: Result: dimensionless.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('airmass_spherical', zenith, radius_ratio);
end
