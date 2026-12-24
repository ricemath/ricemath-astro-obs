function varargout = magnitude_per_pixel(surface_brightness, pixel_area)
    % magnitude_per_pixel  Magnitude per pixel (C: rm_astroobs_magnitude_per_pixel).
    % Usage: out = ricemath.astroobs.magnitude_per_pixel(surface_brightness, pixel_area)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: magnitudes (brightness and pixel area use the same solid-angle unit).; single input gives single output.
    % Measured: pass a scalar struct with value and std_dev for any input;
    % the output is then a struct with value, std_dev, gradient and unavailable.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('magnitude_per_pixel', surface_brightness, pixel_area);
end
