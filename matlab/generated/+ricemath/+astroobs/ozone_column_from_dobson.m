function varargout = ozone_column_from_dobson(dobson)
    % ozone_column_from_dobson  Ozone column from dobson (C: rm_astroobs_ozone_column_from_dobson).
    % Usage: out = ricemath.astroobs.ozone_column_from_dobson(dobson)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: molecules per cm^2 (column in Dobson units).; single input gives single output.
    % Measured: pass a scalar struct with value and std_dev for any input;
    % the output is then a struct with value, std_dev, gradient and unavailable.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('ozone_column_from_dobson', dobson);
end
