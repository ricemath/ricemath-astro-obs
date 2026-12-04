function out = extinction_from_optical_depth(optical_depth)
    % extinction_from_optical_depth  Extinction from optical depth (C function rm_astroobs_extinction_from_optical_depth).
    %
    %   out = ricemath.astroobs.extinction_from_optical_depth(optical_depth)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: optical_depth. Units follow the C header: result in magnitudes per airmass.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('extinction_from_optical_depth', optical_depth);
end
