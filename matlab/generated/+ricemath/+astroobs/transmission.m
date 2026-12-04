function varargout = transmission(optical_depth, airmass)
    % transmission  Transmission (C: rm_astroobs_transmission).
    % Usage: out = ricemath.astroobs.transmission(optical_depth, airmass)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: dimensionless.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('transmission', optical_depth, airmass);
end
