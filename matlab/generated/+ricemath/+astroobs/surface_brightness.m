function out = surface_brightness(magnitude, pixel_area)
    % surface_brightness  Surface brightness (C: rm_astroobs_surface_brightness).
    % Usage: out = ricemath.astroobs.surface_brightness(magnitude, pixel_area)
    % Inputs: real double or single arrays; scalars broadcast and keep array shape. Angles are radians; other units follow the C header.
    % Outputs: Result: magnitudes.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('surface_brightness', magnitude, pixel_area);
end
