function out = airmass_plane_parallel(zenith)
    % airmass_plane_parallel  Airmass plane parallel (C function rm_astroobs_airmass_plane_parallel).
    %
    %   out = ricemath.astroobs.airmass_plane_parallel(zenith)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: zenith. Units follow the C header: result in dimensionless.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('airmass_plane_parallel', zenith);
end
