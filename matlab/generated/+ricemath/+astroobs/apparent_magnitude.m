function out = apparent_magnitude(absolute, distance_pc)
    % apparent_magnitude  Apparent magnitude (C function rm_astroobs_apparent_magnitude).
    %
    %   out = ricemath.astroobs.apparent_magnitude(absolute, distance_pc)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: absolute, distance_pc. Units follow the C header: result in magnitudes.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('apparent_magnitude', absolute, distance_pc);
end
