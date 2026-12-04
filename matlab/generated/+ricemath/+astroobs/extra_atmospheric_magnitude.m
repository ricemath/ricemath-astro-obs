function out = extra_atmospheric_magnitude(magnitude, coefficient, airmass)
    % extra_atmospheric_magnitude  Extra atmospheric magnitude (C function rm_astroobs_extra_atmospheric_magnitude).
    %
    %   out = ricemath.astroobs.extra_atmospheric_magnitude(magnitude, coefficient, airmass)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: magnitude, coefficient, airmass. Units follow the C header: result in magnitudes.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('extra_atmospheric_magnitude', magnitude, coefficient, airmass);
end
