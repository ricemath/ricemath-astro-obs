function out = flux_density_from_st(magnitude)
    % flux_density_from_st  Flux density from st (C function rm_astroobs_flux_density_from_st).
    %
    %   out = ricemath.astroobs.flux_density_from_st(magnitude)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: magnitude. Units follow the C header: result in erg s^-1 cm^-2 A^-1.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('flux_density_from_st', magnitude);
end
