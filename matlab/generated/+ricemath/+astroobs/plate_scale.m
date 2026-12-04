function out = plate_scale(focal_length)
    % plate_scale  Plate scale (C function rm_astroobs_plate_scale).
    %
    %   out = ricemath.astroobs.plate_scale(focal_length)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: focal_length. Units follow the C header: result in radians per length unit.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('plate_scale', focal_length);
end
