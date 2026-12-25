function varargout = flux_corrected_for_extinction(flux, extinction_magnitude)
    % flux_corrected_for_extinction  Flux corrected for extinction (C: rm_astroobs_flux_corrected_for_extinction).
    % Usage: out = ricemath.astroobs.flux_corrected_for_extinction(flux, extinction_magnitude)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: the unit of the flux.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('flux_corrected_for_extinction', flux, extinction_magnitude);
end
