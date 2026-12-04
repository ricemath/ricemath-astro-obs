function [out, err] = count_rate(magnitude, zero_point)
    % count_rate  Count rate (C: rm_astroobs_count_rate).
    % Usage: out = ricemath.astroobs.count_rate(magnitude, zero_point)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: counts per time unit of the zero point.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_astroobs_call(nargout, 'count_rate', magnitude, zero_point);
end
