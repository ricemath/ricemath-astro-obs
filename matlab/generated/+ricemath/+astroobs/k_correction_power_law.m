function varargout = k_correction_power_law(redshift, spectral_index)
    % k_correction_power_law  K correction power law (C: rm_astroobs_k_correction_power_law).
    % Usage: out = ricemath.astroobs.k_correction_power_law(redshift, spectral_index)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: magnitudes.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('k_correction_power_law', redshift, spectral_index);
end
