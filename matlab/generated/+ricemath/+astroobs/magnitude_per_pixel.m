function out = magnitude_per_pixel(surface_brightness, pixel_area)
    % magnitude_per_pixel  Magnitude per pixel (C function rm_astroobs_magnitude_per_pixel).
    %
    %   out = ricemath.astroobs.magnitude_per_pixel(surface_brightness, pixel_area)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: surface_brightness, pixel_area. Units follow the C header: result in magnitudes (brightness and pixel area use the same solid-angle unit).
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('magnitude_per_pixel', surface_brightness, pixel_area);
end
