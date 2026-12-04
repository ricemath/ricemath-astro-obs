function [out, err] = flux_density_from_ab(magnitude)
    % flux_density_from_ab  Flux density from ab (C: rm_astroobs_flux_density_from_ab).
    % Usage: out = ricemath.astroobs.flux_density_from_ab(magnitude)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: Jy.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_astroobs_call(nargout, 'flux_density_from_ab', magnitude);
end
