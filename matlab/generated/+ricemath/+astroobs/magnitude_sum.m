function out = magnitude_sum(magnitude_1, magnitude_2)
    % magnitude_sum  Magnitude sum (C function rm_astroobs_magnitude_sum).
    %
    %   out = ricemath.astroobs.magnitude_sum(magnitude_1, magnitude_2)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: magnitude_1, magnitude_2. Units follow the C header: result in magnitudes.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('magnitude_sum', magnitude_1, magnitude_2);
end
