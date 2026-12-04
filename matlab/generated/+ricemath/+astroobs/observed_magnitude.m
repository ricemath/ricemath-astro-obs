function out = observed_magnitude(magnitude, coefficient, airmass)
    % observed_magnitude  Observed magnitude (C function rm_astroobs_observed_magnitude).
    %
    %   out = ricemath.astroobs.observed_magnitude(magnitude, coefficient, airmass)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: magnitude, coefficient, airmass. Units follow the C header: result in magnitudes.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('observed_magnitude', magnitude, coefficient, airmass);
end
