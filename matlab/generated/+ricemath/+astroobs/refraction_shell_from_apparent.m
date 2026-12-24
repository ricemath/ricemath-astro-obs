function varargout = refraction_shell_from_apparent(apparent_zenith, index, radius_ratio)
    % refraction_shell_from_apparent  Refraction shell from apparent (C: rm_astroobs_refraction_shell_from_apparent).
    % Usage: out = ricemath.astroobs.refraction_shell_from_apparent(apparent_zenith, index, radius_ratio)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: radians.; single input gives single output.
    % Measured: pass a scalar struct with value and std_dev for any input;
    % the output is then a struct with value, std_dev, gradient and unavailable.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('refraction_shell_from_apparent', apparent_zenith, index, radius_ratio);
end
