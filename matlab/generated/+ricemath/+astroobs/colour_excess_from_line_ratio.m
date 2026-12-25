function varargout = colour_excess_from_line_ratio(observed_ratio, intrinsic_ratio, k_numerator, k_denominator)
    % colour_excess_from_line_ratio  Colour excess from line ratio (C: rm_astroobs_colour_excess_from_line_ratio).
    % Usage: out = ricemath.astroobs.colour_excess_from_line_ratio(observed_ratio, intrinsic_ratio, k_numerator, k_denominator)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: magnitudes.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('colour_excess_from_line_ratio', observed_ratio, intrinsic_ratio, k_numerator, k_denominator);
end
