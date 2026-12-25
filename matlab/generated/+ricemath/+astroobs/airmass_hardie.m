function varargout = airmass_hardie(zenith)
    % airmass_hardie  Airmass hardie (C: rm_astroobs_airmass_hardie).
    % Usage: out = ricemath.astroobs.airmass_hardie(zenith)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: dimensionless.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('airmass_hardie', zenith);
end
