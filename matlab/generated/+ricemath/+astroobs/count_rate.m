function out = count_rate(magnitude, zero_point)
    % count_rate  Count rate (C function rm_astroobs_count_rate).
    %
    %   out = ricemath.astroobs.count_rate(magnitude, zero_point)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: magnitude, zero_point. Units follow the C header: result in counts per time unit of the zero point.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('count_rate', magnitude, zero_point);
end
