function out = magnitude_per_pixel(surface_brightness, pixel_area)
    % magnitude_per_pixel  Magnitude per pixel (C: rm_astroobs_magnitude_per_pixel).
    % Usage: out = ricemath.astroobs.magnitude_per_pixel(surface_brightness, pixel_area)
    % Inputs: real double or single arrays; scalars broadcast and keep array shape. Angles are radians; other units follow the C header.
    % Outputs: Result: magnitudes (brightness and pixel area use the same solid-angle unit).; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('magnitude_per_pixel', surface_brightness, pixel_area);
end
