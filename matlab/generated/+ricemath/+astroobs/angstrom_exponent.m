function varargout = angstrom_exponent(tau_1, wavelength_1, tau_2, wavelength_2)
    % angstrom_exponent  Angstrom exponent (C: rm_astroobs_angstrom_exponent).
    % Usage: out = ricemath.astroobs.angstrom_exponent(tau_1, wavelength_1, tau_2, wavelength_2)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: dimensionless.; single input gives single output.
    % Measured: pass a scalar struct with value and std_dev for any input;
    % the output is then a struct with value, std_dev, gradient and unavailable.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('angstrom_exponent', tau_1, wavelength_1, tau_2, wavelength_2);
end
