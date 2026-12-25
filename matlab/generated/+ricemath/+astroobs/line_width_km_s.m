function varargout = line_width_km_s(width, wavelength)
    % line_width_km_s  Line width km s (C: rm_astroobs_line_width_km_s).
    % Usage: out = ricemath.astroobs.line_width_km_s(width, wavelength)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: km/s (width and wavelength in one unit).; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('line_width_km_s', width, wavelength);
end
