function out = refraction_shell_from_true(true_zenith, index, radius_ratio)
    % refraction_shell_from_true  Refraction shell from true (C function rm_astroobs_refraction_shell_from_true).
    %
    %   out = ricemath.astroobs.refraction_shell_from_true(true_zenith, index, radius_ratio)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: true_zenith, index, radius_ratio. Units follow the C header: result in radians.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('refraction_shell_from_true', true_zenith, index, radius_ratio);
end
