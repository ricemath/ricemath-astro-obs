function out = airmass_plane_parallel(zenith)
    % airmass_plane_parallel  Airmass plane parallel (C: rm_astroobs_airmass_plane_parallel).
    % Usage: out = ricemath.astroobs.airmass_plane_parallel(zenith)
    % Inputs: real double or single arrays; scalars broadcast and keep array shape. Angles are radians; other units follow the C header.
    % Outputs: Result: dimensionless.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('airmass_plane_parallel', zenith);
end
