function varargout = velocity_from_redshift(convention, redshift)
    % velocity_from_redshift  Velocity from redshift (C: rm_astroobs_velocity_from_redshift).
    % Usage: out = ricemath.astroobs.velocity_from_redshift(convention, redshift)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: km/s.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('velocity_from_redshift', convention, redshift);
end
