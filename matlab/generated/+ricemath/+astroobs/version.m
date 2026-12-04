function text = version()
    % version  Version text of the C library (C function rm_astroobs_version).
    %
    %   text = ricemath.astroobs.version()
    %
    % Inputs: none. Outputs: text, a char row equal to the crate version.
    % Errors: none.
    %
    % Copyright (c) 2026 Kevin J. Rice

    text = ricemath_astroobs_call('version');
end
