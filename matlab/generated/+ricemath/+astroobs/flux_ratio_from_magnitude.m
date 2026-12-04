function out = flux_ratio_from_magnitude(magnitude_difference)
    % flux_ratio_from_magnitude  Flux ratio from magnitude (C: rm_astroobs_flux_ratio_from_magnitude).
    % Usage: out = ricemath.astroobs.flux_ratio_from_magnitude(magnitude_difference)
    % Inputs: real double or single arrays; scalars broadcast and keep array shape. Angles are radians; other units follow the C header.
    % Outputs: Result: dimensionless.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('flux_ratio_from_magnitude', magnitude_difference);
end
