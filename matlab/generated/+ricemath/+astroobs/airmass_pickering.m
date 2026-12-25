function varargout = airmass_pickering(zenith)
    % airmass_pickering  Airmass pickering (C: rm_astroobs_airmass_pickering).
    % Usage: out = ricemath.astroobs.airmass_pickering(zenith)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: dimensionless.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('airmass_pickering', zenith);
end
