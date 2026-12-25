function varargout = line_width_intrinsic(observed_width, instrumental_width)
    % line_width_intrinsic  Line width intrinsic (C: rm_astroobs_line_width_intrinsic).
    % Usage: out = ricemath.astroobs.line_width_intrinsic(observed_width, instrumental_width)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: the unit of the widths.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('line_width_intrinsic', observed_width, instrumental_width);
end
