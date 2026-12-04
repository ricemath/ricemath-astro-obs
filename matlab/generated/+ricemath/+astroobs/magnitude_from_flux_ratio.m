function out = magnitude_from_flux_ratio(ratio)
    % magnitude_from_flux_ratio  Magnitude from flux ratio (C function rm_astroobs_magnitude_from_flux_ratio).
    %
    %   out = ricemath.astroobs.magnitude_from_flux_ratio(ratio)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: ratio. Units follow the C header: result in magnitudes.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('magnitude_from_flux_ratio', ratio);
end
