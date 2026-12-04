function out = version()
    % version  Version (C: rm_astroobs_version).
    % Usage: out = ricemath.astroobs.version()
    % Inputs: none. Angles are radians; other units follow the C header.
    % Outputs: crate version text (char row); single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('version');
end
