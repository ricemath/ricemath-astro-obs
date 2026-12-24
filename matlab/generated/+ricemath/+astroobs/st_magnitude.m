function varargout = st_magnitude(flux_density)
    % st_magnitude  St magnitude (C: rm_astroobs_st_magnitude).
    % Usage: out = ricemath.astroobs.st_magnitude(flux_density)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: magnitudes (flux density in erg s^-1 cm^-2 A^-1).; single input gives single output.
    % Measured: pass a scalar struct with value and std_dev for any input;
    % the output is then a struct with value, std_dev, gradient and unavailable.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('st_magnitude', flux_density);
end
