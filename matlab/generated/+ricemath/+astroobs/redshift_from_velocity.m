function varargout = redshift_from_velocity(convention, velocity_km_s)
    % redshift_from_velocity  Redshift from velocity (C: rm_astroobs_redshift_from_velocity).
    % Usage: out = ricemath.astroobs.redshift_from_velocity(convention, velocity_km_s)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: dimensionless.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('redshift_from_velocity', convention, velocity_km_s);
end
