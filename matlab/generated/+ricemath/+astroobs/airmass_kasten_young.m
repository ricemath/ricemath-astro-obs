function varargout = airmass_kasten_young(zenith)
    % airmass_kasten_young  Airmass kasten young (C: rm_astroobs_airmass_kasten_young).
    % Usage: out = ricemath.astroobs.airmass_kasten_young(zenith)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: dimensionless.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('airmass_kasten_young', zenith);
end
