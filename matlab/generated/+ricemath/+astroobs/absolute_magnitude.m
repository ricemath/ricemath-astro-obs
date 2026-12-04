function out = absolute_magnitude(magnitude, distance_pc)
    % absolute_magnitude  Absolute magnitude (C function rm_astroobs_absolute_magnitude).
    %
    %   out = ricemath.astroobs.absolute_magnitude(magnitude, distance_pc)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: magnitude, distance_pc. Units follow the C header: result in magnitudes.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('absolute_magnitude', magnitude, distance_pc);
end
