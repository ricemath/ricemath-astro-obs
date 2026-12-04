function out = surface_brightness(magnitude, pixel_area)
    % surface_brightness  Surface brightness (C function rm_astroobs_surface_brightness).
    %
    %   out = ricemath.astroobs.surface_brightness(magnitude, pixel_area)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: magnitude, pixel_area. Units follow the C header: result in magnitudes.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('surface_brightness', magnitude, pixel_area);
end
