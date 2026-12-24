function varargout = rayleigh_optical_depth(tau_ref, wavelength, wavelength_ref, pressure, pressure_ref)
    % rayleigh_optical_depth  Rayleigh optical depth (C: rm_astroobs_rayleigh_optical_depth).
    % Usage: out = ricemath.astroobs.rayleigh_optical_depth(tau_ref, wavelength, wavelength_ref, pressure, pressure_ref)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: dimensionless.; single input gives single output.
    % Measured: pass a scalar struct with value and std_dev for any input;
    % the output is then a struct with value, std_dev, gradient and unavailable.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('rayleigh_optical_depth', tau_ref, wavelength, wavelength_ref, pressure, pressure_ref);
end
