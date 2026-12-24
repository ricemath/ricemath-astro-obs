function varargout = ozone_optical_depth(cross_section, dobson)
    % ozone_optical_depth  Ozone optical depth (C: rm_astroobs_ozone_optical_depth).
    % Usage: out = ricemath.astroobs.ozone_optical_depth(cross_section, dobson)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: dimensionless (cross section in cm^2 per molecule, column in Dobson units).; single input gives single output.
    % Measured: pass a scalar struct with value and std_dev for any input;
    % the output is then a struct with value, std_dev, gradient and unavailable.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('ozone_optical_depth', cross_section, dobson);
end
