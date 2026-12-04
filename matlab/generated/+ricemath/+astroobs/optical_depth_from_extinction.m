function out = optical_depth_from_extinction(coefficient)
    % optical_depth_from_extinction  Optical depth from extinction (C function rm_astroobs_optical_depth_from_extinction).
    %
    %   out = ricemath.astroobs.optical_depth_from_extinction(coefficient)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: coefficient. Units follow the C header: result in dimensionless.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('optical_depth_from_extinction', coefficient);
end
