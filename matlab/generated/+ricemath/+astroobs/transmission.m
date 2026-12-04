function out = transmission(optical_depth, airmass)
    % transmission  Transmission (C: rm_astroobs_transmission).
    % Usage: out = ricemath.astroobs.transmission(optical_depth, airmass)
    % Inputs: real double or single arrays; scalars broadcast and keep array shape. Angles are radians; other units follow the C header.
    % Outputs: Result: dimensionless.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('transmission', optical_depth, airmass);
end
