function varargout = log10_nu_l_nu(flux_density_jy, wavelength, luminosity_distance_pc)
    % log10_nu_l_nu  Log10 nu l nu (C: rm_astroobs_log10_nu_l_nu).
    % Usage: out = ricemath.astroobs.log10_nu_l_nu(flux_density_jy, wavelength, luminosity_distance_pc)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: the log10 of nu L_nu in erg/s (flux density in Jy, wavelength in angstrom, distance in parsec).; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('log10_nu_l_nu', flux_density_jy, wavelength, luminosity_distance_pc);
end
