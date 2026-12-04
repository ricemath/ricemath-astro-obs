function out = transmission(optical_depth, airmass)
    % transmission  Transmission (C function rm_astroobs_transmission).
    %
    %   out = ricemath.astroobs.transmission(optical_depth, airmass)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: optical_depth, airmass. Units follow the C header: result in dimensionless.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('transmission', optical_depth, airmass);
end
